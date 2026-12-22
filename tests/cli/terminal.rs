use super::{Sandbox, FULL, GITS};
use rustix::{
    fs::{self, Mode, OFlags},
    pty::{self, OpenptFlags},
    termios::tcgetattr,
};
use std::{
    fs::File,
    io::{ErrorKind, Read, Write},
    process::Child,
    thread,
    time::{Duration, Instant},
};

// 管道无法复现终端的行缓冲与按键回显。在伪终端中等到每个提示再发送按键。
struct Session(Child);
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub(super) fn interact(
    s: &Sandbox,
    bin: &str,
    args: &[&str],
    steps: &[(&str, &str)],
    exit: i32,
) -> String {
    let mut master = File::from(pty::openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap());
    pty::grantpt(&master).unwrap();
    pty::unlockpt(&master).unwrap();
    let path = pty::ptsname(&master, Vec::new()).unwrap();
    let slave = File::from(
        fs::open(
            path,
            OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .unwrap(),
    );
    let original = tcgetattr(&slave).unwrap();
    fs::fcntl_setfl(&master, OFlags::NONBLOCK).unwrap();
    let mut child = Session(
        s.command(bin)
            .args(args)
            .env("TERM", "xterm-256color")
            .stdin(slave.try_clone().unwrap())
            .stdout(slave.try_clone().unwrap())
            .stderr(slave.try_clone().unwrap())
            .spawn()
            .unwrap(),
    );
    let mut output = vec![];
    let mut pending = steps.iter();
    let mut next = pending.next();
    let mut start = 0;
    let mut buf = [0; 4096];
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        assert!(
            Instant::now() < deadline,
            "等待提示超时 {:?}",
            next.map(|s| s.0)
        );
        match master.read(&mut buf) {
            Ok(n) if n > 0 => {
                output.extend_from_slice(&buf[..n]);
                if let Some((prompt, keys)) = next {
                    if String::from_utf8_lossy(&output[start..]).contains(prompt) {
                        master.write_all(keys.as_bytes()).unwrap();
                        start = output.len();
                        next = pending.next();
                    }
                }
            }
            Err(e) if e.kind() != ErrorKind::WouldBlock => panic!("{e}"),
            _ => {
                if let Some(status) = child.0.try_wait().unwrap() {
                    assert_eq!(
                        status.code(),
                        Some(exit),
                        "{}",
                        String::from_utf8_lossy(&output)
                    );
                    break;
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
    }
    assert!(next.is_none(), "遗漏交互步骤 {:?}", next.map(|s| s.0));
    let text = String::from_utf8_lossy(&output);
    assert!(!text.contains("^[") && !text.contains("dummy-secret"));
    assert_eq!(original.local_modes, tcgetattr(&slave).unwrap().local_modes);
    text.into_owned()
}

#[test]
fn escape_steps_back_from_account_and_hidden_password_ctrl_c_aborts() {
    let s = Sandbox::new();
    s.executable("git-credential-manager", "touch called");
    interact(
        &s,
        GITS,
        &["-a"],
        &[
            ("其他 Git 服务", "2\r"),
            ("自建服务器", "\r"),
            ("浏览器授权", "\r"),
            ("账号 >", "\x1b"),
            ("浏览器授权", "\r"),
            ("账号 >", "alice\r"),
            ("提交用户名 [alice] >", "小李\r"),
            ("提交邮箱 >", "wrong\r"),
            ("请输入正确的提交邮箱。", "a@example.org\r"),
            ("备注（输入 - 清空） >", "工作\r"),
            ("Git 密码（隐藏输入） >", "dummy-secret\x1b"),
            ("备注（输入 - 清空） [工作] >", "\x1b"),
            ("提交邮箱 [a@example.org] >", "\x03"),
        ],
        130,
    );
    assert!(!s.dir().join("called").exists());
    assert!(!s.dir().join("git-switch/accounts.json").exists());
}

#[test]
fn list_opens_and_edits_the_renumbered_account() {
    let s = Sandbox::new();
    s.default_key();
    for name in ["one", "two", "three"] {
        s.add(name);
    }
    s.cli(&["-d2", "-y"]);
    interact(
        &s,
        FULL,
        &["list"],
        &[
            ("U 修改", "\x1b[B"),
            ("›  2.", "\r"),
            ("Esc 返回列表", "\x1b"),
            ("›  2.", "3u"),
            ("请选择菜单中的编号。", "\x7f2U"),
            ("其他 Git 服务", "\r"),
            ("自建服务器", "\r"),
            ("浏览器授权", "2\r"),
            ("账号 [three] >", "\x1b"),
            ("浏览器授权", "\r"),
            ("账号 [three] >", "\r"),
            ("提交用户名 [three] >", "\r"),
            ("提交邮箱 [three@example.org] >", "\r"),
            ("备注（输入 - 清空） >", "updated\r"),
            ("私钥路径", "\r"),
            ("SSH 连接用户", "\r"),
            ("›  2.", "u"),
            ("其他 Git 服务", "\r"),
            ("自建服务器", "\r"),
            ("浏览器授权", "\r"),
            ("账号 [three] >", "\r"),
            ("提交用户名 [three] >", "\r"),
            ("提交邮箱 [three@example.org] >", "\r"),
            ("备注（输入 - 清空） [updated] >", "updated twice\r"),
            ("私钥路径", "\r"),
            ("SSH 连接用户", "\r"),
            ("›  2.", "u"),
            ("其他 Git 服务", "\x1b"),
            ("›  2.", "\x1b"),
        ],
        0,
    );
    assert!(s.cli(&["-l", "2"]).contains("updated twice"));
    assert!(!s.cli(&["-l", "1"]).contains("updated"));
}

#[test]
fn only_the_list_accepts_delete_and_confirmation_is_mandatory() {
    let s = Sandbox::new();
    s.add("alice");
    s.add("bob");
    interact(
        &s,
        GITS,
        &["-l"],
        &[
            ("D 删除", "2\r"),
            ("Esc 返回列表", "du\x1b"),
            ("›  2.", "d"),
            ("[y/N] >", "\r"),
            ("›  2.", "D"),
            ("[y/N] >", "n\r"),
            ("›  2.", "d"),
            ("[y/N] >", "\x1b"),
            ("›  2.", "9d"),
            ("请选择菜单中的编号。", "\x1b[3~2d"),
            ("[y/N] >", "y\r"),
            ("›  1.", "\x1b"),
        ],
        0,
    );
    let list = s.cli(&["-l"]);
    assert!(list.contains("alice") && !list.contains("bob"));
}
