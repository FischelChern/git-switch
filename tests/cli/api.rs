use super::{terminal::interact, Sandbox, FULL, GITS};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const HTTP: (&str, &str) = ("[y/N] >", "y\r");
const DONE: (&str, &str) = ("demo-repo", "\x1b");
const PROMPT: &str = "API 令牌（隐藏输入） >";

// 每个用例有自己的临时 HOME。模拟助手只存放测试字符串，日志仅含操作和命名空间。
fn manager(s: &Sandbox) {
    s.executable(
        "git-credential-manager",
        r#"
set -eu
test "$GCM_PROVIDER" = generic
case "$GCM_NAMESPACE" in git-switch-*) ;; *) exit 1 ;; esac
test "$#" = 1
echo "$1 $GCM_NAMESPACE" >> "$HOME/ops"
file="$HOME/vault-$GCM_NAMESPACE"
case "$1" in
    store) grep -E '^(username|password)=' > "$file" ;;
    get)
        cat >/dev/null
        case "$GCM_NAMESPACE" in *-api-*) test "$GCM_INTERACTIVE" = false ;; esac
        cat "$file" ;;
    erase) cat >/dev/null; rm -f "$file" ;;
    *) exit 1 ;;
esac"#,
    );
}

fn ops(s: &Sandbox) -> String {
    fs::read_to_string(s.dir().join("ops")).unwrap_or_default()
}

fn db(s: &Sandbox) -> String {
    fs::read_to_string(s.dir().join("git-switch/accounts.json")).unwrap()
}

// 只监听回环地址。限定等待时间，避免缺失请求导致 CI 一直等待。
fn server(expected: &'static [(&str, u16)]) -> (String, JoinHandle<()>) {
    server_at("", expected)
}

fn server_at(base: &'static str, expected: &'static [(&str, u16)]) -> (String, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    listener.set_nonblocking(true).unwrap();
    let handle = thread::spawn(move || {
        for (token, status) in expected {
            for identity in [true, false] {
                let deadline = Instant::now() + Duration::from_secs(15);
                let mut stream = loop {
                    match listener.accept() {
                        Ok((socket, _)) => break socket,
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            assert!(Instant::now() < deadline, "缺少 API 请求");
                            thread::sleep(Duration::from_millis(5));
                        }
                        Err(e) => panic!("{e}"),
                    }
                };
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut lines = BufReader::new(&stream).lines().map(Result::unwrap);
                let request = lines.next().unwrap();
                assert!(!request.contains("dummy-secret"));
                if identity {
                    assert!(request.starts_with(&format!("GET {base}/api/v5/user HTTP/")));
                } else {
                    assert!(request.starts_with(&format!("GET {base}/api/v5/user/repos?")));
                    assert!(request.contains("affiliation=admin&visibility=all"));
                    assert!(!request.contains("type="));
                }
                let header = lines
                    .take_while(|line| !line.is_empty())
                    .find(|line| line.to_ascii_lowercase().starts_with("authorization:"))
                    .unwrap();
                assert_eq!(
                    header.split_once(": ").unwrap().1,
                    format!("Bearer {token}")
                );
                let mismatch = *token == "dummy-secret-wrong-account";
                let body = if mismatch {
                    r#"{"login":"other"}"#
                } else if identity {
                    r#"{"login":"Alice"}"#
                } else {
                    r#"[{"full_name":"alice/demo-repo","private":true},{"full_name":"lab/team-repo","private":true,"namespace":{"type":"enterprise","path":"lab"}}]"#
                };
                write!(stream, "HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
                if *status != 200 || mismatch {
                    break;
                }
            }
        }
    });
    (origin, handle)
}

fn add(s: &Sandbox, origin: &str, mode: &str) {
    let args = [
        "add",
        "--provider",
        "gitee",
        "--host",
        origin,
        "--mode",
        mode,
        "--account",
        "alice",
        "--email",
        "a@example.org",
    ];
    if mode == "ssh" {
        s.default_key();
        s.cli(&args);
    } else {
        let prompt = if mode == "password" {
            "Git 密码（隐藏输入）"
        } else {
            "Git 令牌（隐藏输入）"
        };
        interact(s, GITS, &args, &[HTTP, (prompt, "dummy-secret-git\r")], 0);
    }
}

#[test]
fn ssh_web_ports_keep_the_deployment_path_and_separate_api_tokens() {
    let s = Sandbox::new();
    manager(&s);
    let (origin, primary) = server_at(
        "/services/scm",
        &[("dummy-secret-one", 200), ("dummy-secret-one", 200)],
    );
    let (alternate, secondary) = server_at(
        "/services/scm",
        &[("dummy-secret-two", 200), ("dummy-secret-two", 200)],
    );
    let port = alternate.rsplit_once(':').unwrap().1;
    let default = ["1", "-r"];
    let custom = ["1", "-r", "--api-port", port];
    add(&s, &format!("{origin}/services/scm"), "ssh");
    interact(
        &s,
        GITS,
        &default,
        &[HTTP, (PROMPT, "dummy-secret-one\r"), DONE],
        0,
    );
    interact(
        &s,
        GITS,
        &custom,
        &[HTTP, (PROMPT, "dummy-secret-two\r"), DONE],
        0,
    );
    for args in [&default[..], &custom[..]] {
        assert!(s.invoke(GITS, args, "y\n", true).contains("demo-repo"));
    }
    s.cli(&["-d1", "-y"]);
    assert_eq!(ops(&s).matches("erase ").count(), 2);
    primary.join().unwrap();
    secondary.join().unwrap();
}

#[test]
fn password_and_api_are_separate_even_after_deletion_and_renumbering() {
    let s = Sandbox::new();
    manager(&s);
    let (origin, task) = server(&[
        ("dummy-secret-first", 200),
        ("dummy-secret-first", 200),
        ("dummy-secret-once", 200),
        ("dummy-secret-first", 200),
        ("dummy-secret-second", 200),
        ("dummy-secret-second", 200),
    ]);
    for name in ["a", "b", "c", "d"] {
        s.add(name);
    }
    add(&s, &origin, "password");
    add(&s, &origin, "password");
    s.repo(&format!("{origin}/alice/test.git"));
    s.cli(&["5", "-y"]);
    let out = interact(
        &s,
        GITS,
        &["5", "-r"],
        &[HTTP, (PROMPT, "dummy-secret-first\r"), DONE],
        0,
    );
    assert!(out.contains("已为该账号保存") && out.contains("共 2 个") && out.contains("私有"));
    s.invoke(GITS, &["-u5", "--note", "work"], "y\n", true);
    assert!(s
        .invoke(FULL, &["5", "repo", "list"], "y\n", true)
        .contains("lab/team-repo"));
    let before = (ops(&s), db(&s));
    let out = interact(
        &s,
        FULL,
        &["5", "-r", "--ask-token"],
        &[HTTP, (PROMPT, "dummy-secret-once\r"), DONE],
        0,
    );
    assert!(!out.contains("已为该账号保存"));
    assert_eq!((ops(&s), db(&s)), before);
    s.invoke(GITS, &["5", "-r", "-l"], "y\n", true);
    interact(
        &s,
        GITS,
        &["6", "-r"],
        &[HTTP, (PROMPT, "dummy-secret-second\r"), DONE],
        0,
    );
    let git = s.invoke(
        "git",
        &["credential", "fill"],
        &format!("url={origin}\n\n"),
        true,
    );
    assert!(git.contains("password=dummy-secret-git"));
    assert!(!db(&s).contains("dummy-secret"));
    for file in [".git/config", "git-switch/repositories/5.json"] {
        assert!(!fs::read_to_string(s.dir().join(file))
            .unwrap()
            .contains("dummy-secret"));
    }
    s.cli(&["-d5", "-y"]);
    assert_eq!(ops(&s).matches("erase ").count(), 2);
    s.invoke(GITS, &["5", "-r"], "y\n", true);
    task.join().unwrap();
}

#[test]
fn previous_combined_profile_never_sends_a_login_password_as_a_gitee_token() {
    let s = Sandbox::new();
    manager(&s);
    let (origin, task) = server(&[("dummy-secret-api", 200)]);
    let path = s.dir().join("git-switch/accounts.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let legacy = serde_json::json!({"next_id": 9, "profiles": [{
        "id": 8, "name": "Alice", "account": "alice", "mode": "token",
        "provider": "gitee", "host": origin.strip_prefix("http://").unwrap(),
        "email": "a@example.org", "protocol": "http", "note": ""
    }]})
    .to_string();
    fs::write(&path, &legacy).unwrap();
    assert!(s.cli(&["-l", "1"]).contains("账号密码"));
    assert_eq!(db(&s), legacy);
    interact(
        &s,
        GITS,
        &["1", "-r"],
        &[
            HTTP,
            ("另存为此档案的 API 令牌", "n\r"),
            (PROMPT, "dummy-secret-api\r"),
            DONE,
        ],
        0,
    );
    assert_eq!(ops(&s).lines().count(), 1);
    assert!(ops(&s).starts_with("store git-switch-") && ops(&s).contains("-api-"));
    let next: serde_json::Value = serde_json::from_str(&db(&s)).unwrap();
    assert_eq!(next["profiles"][0]["id"], 8);
    assert_eq!(next["profiles"][0]["mode"], "password");
    task.join().unwrap();
}

#[test]
fn ssh_prompts_again_on_expiry_and_never_saves_rejected_or_cancelled_tokens() {
    let s = Sandbox::new();
    manager(&s);
    let (origin, task) = server(&[
        ("dummy-secret-invalid", 401),
        ("dummy-secret-old", 200),
        ("dummy-secret-old", 401),
        ("dummy-secret-new", 200),
        ("dummy-secret-new", 200),
    ]);
    add(&s, &origin, "ssh");
    let before = db(&s);
    interact(
        &s,
        GITS,
        &["1", "-r"],
        &[HTTP, (PROMPT, "dummy-secret\x1b"), ("[y/N] >", "\x03")],
        130,
    );
    let rejected = interact(
        &s,
        GITS,
        &["1", "-r"],
        &[HTTP, (PROMPT, "dummy-secret-invalid\r")],
        1,
    );
    assert!(rejected.contains("HTTP 401"));
    assert!(ops(&s).is_empty());
    assert_eq!(before, db(&s));
    interact(
        &s,
        GITS,
        &["1", "-r"],
        &[HTTP, (PROMPT, "dummy-secret-old\r"), DONE],
        0,
    );
    let renewed = interact(
        &s,
        GITS,
        &["1", "-r"],
        &[HTTP, (PROMPT, "dummy-secret-new\r"), DONE],
        0,
    );
    assert!(renewed.contains("请输入新令牌"));
    s.invoke(GITS, &["1", "-r"], "y\n", true);
    s.cli(&["del", "1", "-y"]);
    assert!(s.dir().join(".ssh/id_ed25519").exists());
    assert_eq!(ops(&s).matches("store ").count(), 2);
    assert_eq!(ops(&s).matches("erase ").count(), 1);
    task.join().unwrap();
}

#[test]
fn explicit_token_reuses_the_git_slot_and_mode_changes_remove_only_old_credentials() {
    let s = Sandbox::new();
    manager(&s);
    let (origin, task) = server(&[("dummy-secret-api", 200), ("dummy-secret-git", 200)]);
    add(&s, &origin, "password");
    interact(
        &s,
        GITS,
        &["1", "-r"],
        &[HTTP, (PROMPT, "dummy-secret-api\r"), DONE],
        0,
    );
    interact(
        &s,
        GITS,
        &["-u1", "--mode", "token"],
        &[HTTP, HTTP, ("Git 令牌（隐藏输入）", "dummy-secret-git\r")],
        0,
    );
    assert!(!db(&s).contains("api_scopes"));
    assert_eq!(ops(&s).matches("erase ").count(), 2);
    let out = s.invoke(FULL, &["1", "-r"], "y\n", true);
    assert!(out.contains("demo-repo"));
    assert!(!ops(&s).lines().last().unwrap().contains("-api-"));
    assert!(!db(&s).contains("dummy-secret"));
    task.join().unwrap();
}

#[test]
fn existing_token_requires_confirmation_and_keeps_the_external_credential_independent() {
    let s = Sandbox::new();
    manager(&s);
    let (origin, task) = server(&[
        ("dummy-secret-external", 200),
        ("dummy-secret-external", 200),
        ("dummy-secret-external", 200),
        ("dummy-secret-wrong-account", 200),
    ]);
    s.executable(
        "git-credential-external",
        r#"
set -eu
echo "$1" >> "$HOME/external-ops"
test "$1" = get
test "$GIT_TERMINAL_PROMPT" = 0
test "$GCM_INTERACTIVE" = never
grep -q '^username=alice$'
echo username=alice
echo password=dummy-secret-external"#,
    );
    s.git(&["config", "--global", "credential.helper", "external"]);
    s.invoke(
        GITS,
        &[
            "add",
            "--provider",
            "gitee",
            "--host",
            &origin,
            "--mode",
            "existing",
            "--account",
            "alice",
            "--email",
            "a@b",
        ],
        "y\n",
        true,
    );
    let history = s.dir().join("external-ops");
    let before = db(&s);
    let failed = s.invoke(GITS, &["1", "-r"], "y\n", false);
    assert!(failed.contains("--use-git-token"));
    assert!(!history.exists() && ops(&s).is_empty());
    let once = s.invoke(GITS, &["1", "-r", "--use-git-token"], "y\n", true);
    assert!(once.contains("lab/team-repo") && !once.contains("dummy-secret"));
    assert_eq!(db(&s), before);
    assert!(ops(&s).is_empty());
    let out = interact(
        &s,
        GITS,
        &["1", "-r"],
        &[HTTP, ("另存为此档案的 API 令牌", "y\r"), DONE],
        0,
    );
    assert!(out.contains("已为该账号保存"));
    s.invoke(GITS, &["1", "-r"], "y\n", true);
    let cache = s.dir().join("git-switch/repositories/1.json");
    let before = (db(&s), ops(&s), fs::read(&cache).unwrap());
    let denied = interact(
        &s,
        GITS,
        &["1", "-r", "--ask-token"],
        &[HTTP, (PROMPT, "dummy-secret-wrong-account\r")],
        1,
    );
    assert!(denied.contains("API 账号与档案不匹配"));
    assert_eq!((db(&s), ops(&s), fs::read(&cache).unwrap()), before);
    s.cli(&["-d1", "-y"]);
    assert_eq!(fs::read_to_string(history).unwrap(), "get\nget\n");
    assert_eq!(ops(&s).lines().count(), 3);
    assert!(ops(&s).lines().all(|line| line.contains("-api-")));
    task.join().unwrap();
}

#[test]
fn fresh_password_cannot_be_reused_and_confirmed_legacy_token_survives_metadata_edit() {
    let s = Sandbox::new();
    manager(&s);
    let (origin, task) = server(&[("dummy-secret-git", 200)]);
    add(&s, &origin, "password");
    let before = ops(&s);
    s.invoke(GITS, &["1", "-r", "--use-git-token"], "y\n", false);
    assert_eq!(ops(&s), before);
    let mut legacy: serde_json::Value = serde_json::from_str(&db(&s)).unwrap();
    legacy.as_object_mut().unwrap().remove("separate_auth");
    legacy["profiles"][0]["mode"] = "token".into();
    fs::write(s.dir().join("git-switch/accounts.json"), legacy.to_string()).unwrap();
    s.invoke(GITS, &["-u1", "--note", "legacy"], "y\n", true);
    let before = db(&s);
    assert!(s
        .invoke(GITS, &["1", "-r", "--use-git-token"], "y\n", true)
        .contains("demo-repo"));
    assert_eq!(db(&s), before);
    assert_eq!(ops(&s).matches("get ").count(), 1);
    assert!(!ops(&s).contains("-api-"));
    task.join().unwrap();
    interact(
        &s,
        GITS,
        &["-u1", "--login"],
        &[HTTP, ("Git 密码（隐藏输入） >", "dummy-secret-new\r")],
        0,
    );
    assert!(!db(&s).contains("legacy_auth"));
    let before = ops(&s);
    s.invoke(GITS, &["1", "-r", "--use-git-token"], "y\n", false);
    assert_eq!(ops(&s), before);
}

#[test]
fn wrong_external_identity_and_git_switch_managed_helpers_are_rejected() {
    let s = Sandbox::new();
    s.cli(&[
        "add",
        "--mode",
        "existing",
        "--provider",
        "github",
        "--account",
        "alice",
        "--email",
        "a@b",
    ]);
    s.executable(
        "git-credential-wrong",
        "cat >/dev/null; echo username=bob; echo password=dummy-secret",
    );
    s.git(&["config", "--global", "credential.helper", "wrong"]);
    let args = ["1", "-r", "--use-git-token"];
    let out = s.fail(&args);
    assert!(out.contains("与档案不匹配") && !out.contains("dummy-secret"));
    s.git(&[
        "config",
        "--global",
        "credential.https://github.com.helper",
        "!env GCM_NAMESPACE=git-switch-fake touch called",
    ]);
    assert!(s.fail(&args).contains("与档案不匹配"));
    assert!(!s.dir().join("called").exists());
}

#[test]
fn external_helper_overrides_a_global_managed_account_for_git_and_api() {
    let s = Sandbox::new();
    manager(&s);
    let (origin, task) = server(&[("dummy-secret-external", 200)]);
    let helper = s.dir().join("git-credential-native");
    s.executable("git-credential-native",
        "test \"$1\" = get && cat >/dev/null && echo username=alice && echo password=dummy-secret-external");
    let key = format!("credential.{origin}.helper");
    s.git(&["config", "--global", &key, helper.to_str().unwrap()]);
    add(&s, &origin, "token");
    s.invoke(
        GITS,
        &[
            "add",
            "--provider",
            "gitee",
            "--mode",
            "existing",
            "--host",
            &origin,
            "--account",
            "alice",
            "--email",
            "a@b",
        ],
        "y\n",
        true,
    );
    s.cli(&["-g", "1", "-y"]);
    let global = s.git(&["config", "--global", "--get-all", &key]);
    assert!(global.contains("GCM_NAMESPACE=git-switch-"));
    s.repo(&format!("{origin}/alice/demo.git"));
    s.invoke(GITS, &["2", "-r", "--use-git-token"], "y\n", true);
    for (profile, expected) in [("1", "git"), ("2", "external")] {
        s.cli(&[profile, "-y"]);
        let cred = s.invoke(
            "git",
            &["credential", "fill"],
            &format!("url={origin}/alice/demo.git\n\n"),
            true,
        );
        assert!(cred.contains(&format!("password=dummy-secret-{expected}")));
    }
    assert_eq!(global, s.git(&["config", "--global", "--get-all", &key]));
    s.cli(&["reset", "-y"]);
    s.cli(&["-g", "reset", "-y"]);
    assert_eq!(
        s.git(&["config", "--global", &key]),
        helper.to_str().unwrap()
    );
    task.join().unwrap();
}

#[test]
fn a_saved_api_token_for_a_different_user_can_be_replaced_without_touching_git() {
    let s = Sandbox::new();
    manager(&s);
    let (origin, task) = server(&[
        ("dummy-secret-old", 200),
        ("dummy-secret-wrong-account", 200),
        ("dummy-secret-new", 200),
        ("dummy-secret-new", 200),
    ]);
    add(&s, &origin, "password");
    interact(
        &s,
        GITS,
        &["1", "-r"],
        &[HTTP, (PROMPT, "dummy-secret-old\r"), DONE],
        0,
    );
    let log = ops(&s);
    let api = log
        .lines()
        .find(|line| line.contains("-api-"))
        .unwrap()
        .strip_prefix("store ")
        .unwrap();
    fs::write(
        s.dir().join(format!("vault-{api}")),
        "username=alice\npassword=dummy-secret-wrong-account\n",
    )
    .unwrap();
    let out = interact(
        &s,
        GITS,
        &["1", "-r"],
        &[HTTP, (PROMPT, "dummy-secret-new\r"), DONE],
        0,
    );
    assert!(out.contains("API 账号与档案不匹配"));
    s.invoke(GITS, &["1", "-r"], "y\n", true);
    assert!(ops(&s).lines().skip(1).all(|line| line.contains("-api-")));
    task.join().unwrap();
}
