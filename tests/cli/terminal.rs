use super::{Sandbox, FULL, GITS};
use rustix::{
    fs::{self, Mode, OFlags},
    pty::{self, OpenptFlags},
    termios::{tcgetattr, tcsetwinsize, Winsize},
};
use std::{
    fs::File,
    io::{ErrorKind, Read, Write},
    os::unix::process::CommandExt,
    process::{Child, Command},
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
    let mut cmd = s.command(bin);
    cmd.args(args).env("TERM", "xterm-256color");
    terminal(cmd, (100, 24), steps, exit)
}

fn terminal(
    mut cmd: Command,
    (cols, rows): (u16, u16),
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
    tcsetwinsize(
        &slave,
        Winsize {
            ws_col: cols,
            ws_row: rows,
            ws_xpixel: 0,
            ws_ypixel: 0,
        },
    )
    .unwrap();
    let original = tcgetattr(&slave).unwrap();
    fs::fcntl_setfl(&master, OFlags::NONBLOCK).unwrap();
    // crossterm 优先从 /dev/tty 获取尺寸。脱离运行 cargo 的终端，使用上面的伪终端尺寸。
    // SAFETY: fork 与 exec 之间只调用异步信号安全的 setsid，不分配内存、不获取锁。
    unsafe {
        cmd.pre_exec(|| rustix::process::setsid().map(|_| ()).map_err(Into::into));
    }
    let mut child = Session(
        cmd.stdin(slave.try_clone().unwrap())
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
    assert_eq!(
        text.matches("\x1b[?1049h").count(),
        text.matches("\x1b[?1049l").count(),
        "退出时须恢复主屏幕"
    );
    assert_eq!(
        text.matches("\x1b[?25l").count(),
        text.matches("\x1b[?25h").count(),
        "退出时须恢复光标"
    );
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

#[test]
fn styled_help_is_grouped_and_respects_terminal_capabilities() {
    use unicode_width::UnicodeWidthStr;
    let s = Sandbox::new();
    let help = || {
        let mut cmd = s.command(GITS);
        cmd.arg("-h")
            .env("TERM", "xterm-256color")
            .env_remove("NO_COLOR");
        cmd
    };
    let styled = terminal(help(), (96, 42), &[], 0);
    assert!(styled.contains("\x1b[") && styled.contains("身份与绑定"));
    assert!(styled.find("gits update 2").unwrap() < styled.find("身份与绑定").unwrap());
    for (key, value) in [("NO_COLOR", "1"), ("TERM", "dumb")] {
        let mut cmd = help();
        cmd.env(key, value);
        let narrow = terminal(cmd, (40, 24), &[], 0);
        assert!(!narrow.contains('\x1b'));
        assert!(narrow.contains("gits 4 -r --use-git-token") && narrow.contains("不另存"));
        assert!(narrow.lines().all(|line| line.width() < 40), "{narrow}");
    }
    let plain = help().output().unwrap();
    assert!(plain.status.success());
    let plain = String::from_utf8(plain.stdout).unwrap();
    assert!(!plain.contains('\x1b') && !plain.contains("身份与绑定"));
    assert!(plain.starts_with("git-switch ") && plain.contains(" (Rust)  ·  gits"));
}

#[test]
fn narrow_account_list_and_scrollable_details_keep_the_selection() {
    let s = Sandbox::new();
    s.add("alice");
    s.add("bob");
    s.cli(&[
        "-u2",
        "--note",
        "一段很长的中文备注，便于在很小的窗口里核对换行和翻页。",
    ]);
    let mut cmd = s.command(GITS);
    cmd.arg("-l")
        .env("TERM", "xterm-256color")
        .env("NO_COLOR", "1");
    let output = terminal(
        cmd,
        (36, 7),
        &[
            ("›  1.", "2\r"),
            ("Esc 返回列表", "\x1b[F"),
            ("本地仓库", "\x1b"),
            ("›  2.", "\x1b"),
        ],
        0,
    );
    assert!(output.contains("bob") && output.contains("2 / 2"));
    assert!(!output.contains("\x1b[1m") && !output.contains("\x1b[38;"));
}

#[test]
fn cancelling_details_restores_the_main_screen_before_printing_the_error() {
    let s = Sandbox::new();
    s.add("alice");
    let text = interact(
        &s,
        GITS,
        &["-l"],
        &[("›  1.", "\r"), ("Esc 返回列表", "\x03")],
        130,
    );
    assert!(text.rfind("\x1b[?1049l").unwrap() < text.rfind("已取消").unwrap());
    assert!(s.cli(&["-l"]).contains("alice"));
}
