use std::{
    env, fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};
use tempfile::TempDir;

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "cli/api.rs"]
mod api;
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "cli/terminal.rs"]
mod terminal;

const GITS: &str = env!("CARGO_BIN_EXE_gits");
const FULL: &str = env!("CARGO_BIN_EXE_git-switch");

struct Sandbox(TempDir);
impl Sandbox {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }
    fn dir(&self) -> &Path {
        self.0.path()
    }
    fn command(&self, tool: &str) -> Command {
        let mut command = Command::new(tool);
        for (key, _) in env::vars_os() {
            let name = key.to_string_lossy();
            if name.starts_with("GIT_") || name.starts_with("GCM_") {
                command.env_remove(key);
            }
        }
        let path = env::join_paths(
            std::iter::once(self.dir().to_path_buf())
                .chain(env::split_paths(&env::var_os("PATH").unwrap())),
        )
        .unwrap();
        command
            .current_dir(self.dir())
            .env("PATH", path)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.dir().join(".gitconfig"))
            .env("GIT_TERMINAL_PROMPT", "0");
        for key in ["HOME", "USERPROFILE", "XDG_CONFIG_HOME", "APPDATA"] {
            command.env(key, self.dir());
        }
        command
    }
    fn invoke(&self, tool: &str, args: &[&str], input: &str, success: bool) -> String {
        let mut child = self
            .command(tool)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.success(), success, "{tool} {args:?} {text}");
        text.trim().to_string()
    }
    fn cli(&self, args: &[&str]) -> String {
        self.invoke(GITS, args, "", true)
    }
    fn git(&self, args: &[&str]) -> String {
        self.invoke("git", args, "", true)
    }
    fn fail(&self, args: &[&str]) -> String {
        self.invoke(GITS, args, "", false)
    }
    fn add(&self, account: &str) {
        // 用已导入的 Git 身份测试本地绑定，避免访问开发机的凭证库。
        let dir = self.dir().join("git-switch");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("accounts.json");
        let mut db: serde_json::Value = if path.exists() {
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap()
        } else {
            serde_json::json!({"next_id": 1, "profiles": []})
        };
        let id = db["next_id"].as_u64().unwrap();
        db["profiles"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "id": id, "name": account, "account": account, "mode": "existing",
                "email": format!("{account}@example.org"), "note": "", "protocol": "https",
                "provider":"github", "host":"github.com"
            }));
        db["next_id"] = (id + 1).into();
        fs::write(path, serde_json::to_vec(&db).unwrap()).unwrap();
    }
    fn default_key(&self) {
        let dir = self.dir().join(".ssh");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("id_ed25519"), "test fixture").unwrap();
    }
    fn repo(&self, url: &str) {
        self.git(&["init", "-q"]);
        self.git(&["remote", "add", "origin", url]);
    }
    fn ssh(&self) {
        let file = self.dir().join("private key's copy");
        fs::write(&file, "test fixture").unwrap();
        self.cli(&[
            "add",
            "--mode",
            "ssh",
            "--account",
            "alice",
            "--email",
            "a@example.org",
            "--key",
            file.to_str().unwrap(),
        ]);
    }
    #[cfg(unix)]
    fn executable(&self, file: &str, script: &str) {
        use std::os::unix::fs::PermissionsExt;
        let path = self.dir().join(file);
        fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

#[test]
fn existing_credentials_are_selectable_only_on_the_three_supported_hosts() {
    let s = Sandbox::new();
    for provider in ["github", "gitee", "gitea"] {
        s.cli(&[
            "add",
            "--provider",
            provider,
            "--mode",
            "existing",
            "--account",
            "alice",
            "--email",
            "a@b",
        ]);
    }
    s.cli(&["-u1", "--mode", "existing"]);
    let before = fs::read(s.dir().join("git-switch/accounts.json")).unwrap();
    s.fail(&[
        "add",
        "--provider",
        "gitlab",
        "--mode",
        "existing",
        "--account",
        "alice",
        "--email",
        "a@b",
    ]);
    assert!(s
        .fail(&["add", "--provider", "github", "--mode", "password"])
        .contains("GitHub.com"));
    s.fail(&["-u1", "--mode", "existing", "--login"]);
    s.fail(&["-u1", "--mode", "other"]);
    s.fail(&["1", "-r", "--ask-token", "--use-git-token"]);
    assert!(s.cli(&["-l", "1"]).contains("alice"));
    assert_eq!(
        fs::read(s.dir().join("git-switch/accounts.json")).unwrap(),
        before
    );
}
#[test]
fn display_commands_tolerate_a_closed_pipe() {
    let s = Sandbox::new();
    s.add("alice");
    s.repo("https://github.com/alice/demo.git");
    s.cli(&["1"]);
    for args in [
        &["--help"][..],
        &["-l"],
        &["-l", "1"],
        &["current"],
        &["--version"],
    ] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let result = s.command(GITS).args(args).stdout(writer).output().unwrap();
        assert!(
            result.status.success() && result.stderr.is_empty(),
            "{args:?} {:?}: {}",
            result.status,
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

#[test]
fn both_commands_and_help_in_ten_languages() {
    let s = Sandbox::new();
    let mut distinct = std::collections::HashSet::new();
    for language in [
        "en", "zh-CN", "zh-TW", "fr", "es", "pt", "hi", "ar", "id", "bn",
    ] {
        s.cli(&["-s", "language", language]);
        let output = s.cli(&["help"]);
        let add = s.cli(&["add", "-h"]);
        assert!(
            add.contains("--mode password|ssh|token|browser") && add.contains("--mode existing")
        );
        assert!(output.contains("gits -g 3"));
        assert!(output.contains("  U ") && output.contains("  D "));
        for exe in [GITS, FULL] {
            for flag in ["-h", "--help", "help"] {
                assert_eq!(s.invoke(exe, &[flag], "", true), output);
            }
        }
        distinct.insert(output);
    }
    assert_eq!(distinct.len(), 10);
    assert_eq!(s.cli(&["-v"]), s.invoke(FULL, &["--version"], "", true));
    s.fail(&["setting", "language", "bad"]);
}
#[test]
fn arabic_language_menu_keeps_the_number_on_the_left() {
    let s = Sandbox::new();
    let list = s.invoke(GITS, &["-s", "language"], "7\n", true);
    assert!(list.contains("7.   Arabic · العربية"));
    let arabic = s.cli(&["-h"]);
    let selected = s.invoke(FULL, &["setting", "language"], "0\n", true);
    assert!(selected.contains("7. • Arabic · العربية"));
    assert_eq!(s.cli(&["-h"]), arabic);
    s.cli(&["-s", "language", "ar"]);
    assert_eq!(s.cli(&["-h"]), arabic);
}
#[test]
fn menus_preserve_data_on_cancel() {
    let s = Sandbox::new();
    s.add("alice");
    let menu = s.invoke(GITS, &["-s"], "3\n0\n1\n1\n", true);
    assert!(menu.contains("1. 语言") && menu.contains("2. 更新") && menu.contains("3. 卸载"));
    assert!(s.cli(&["-h"]).contains("Settings"));
    assert!(s
        .invoke(FULL, &["setting"], "1\n10\n", true)
        .contains("Indonesia"));
    assert!(s.cli(&["-l"]).contains("alice"));
}
#[test]
fn wizard_shortcuts_stable_ids_and_columns() {
    let s = Sandbox::new();
    s.default_key();
    s.invoke(
        GITS,
        &["add"],
        "2\n1\n2\nli\n小李\nli@example.org\n公司\n\n\n",
        true,
    );
    s.add("bob");
    let table = s.cli(&["list"]);
    assert!(table.contains("小李") && table.contains("公司"));
    assert_eq!(
        table
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>(),
        ["编号", "Git", "平台", "用户名", "账号", "备注"]
    );
    s.cli(&["-u2", "--note", "个人"]);
    s.cli(&["-u", "2", "--name", "Bob"]);
    s.invoke(GITS, &["del"], "1\ny\n", true);
    s.add("third");
    assert!(!s.cli(&["-l"]).contains("小李"));
    assert!(s.cli(&["-l"]).contains("Bob"));
    s.invoke(GITS, &["-d2"], "n\n", false);
    s.fail(&["-d", "3", "-y"]);
    s.cli(&["-d", "2", "-y"]);
    assert!(s.cli(&["list"]).contains("个人"));
}

#[test]
fn compact_numbers_keep_stable_git_bindings_and_do_not_reuse_ids() {
    let s = Sandbox::new();
    for name in ["alice", "bob", "carol"] {
        s.add(name);
    }
    s.repo("https://github.com/org/demo.git");
    s.cli(&["-g", "3"]);
    s.cli(&["3"]);
    let local = s.git(&["config", "--local", "git-switch.state"]);
    let global = s.git(&["config", "--global", "git-switch.state"]);
    s.cli(&["-d2", "-y"]);
    assert_eq!(s.git(&["config", "--local", "git-switch.state"]), local);
    assert_eq!(s.git(&["config", "--global", "git-switch.state"]), global);
    assert!(s.cli(&["current"]).contains("2  carol"));
    assert!(s.cli(&["-g", "current"]).contains("2  carol"));
    let list = s.cli(&["list"]);
    assert!(list
        .lines()
        .any(|row| row.starts_with('2') && row.contains("carol")));
    assert!(!list.contains("bob"));
    s.fail(&["3"]);
    s.cli(&["-u2", "--note", "updated"]);
    let detail = s.cli(&["-l", "2"]);
    assert!(detail.contains("#2") && detail.contains("updated") && detail.contains("carol"));
    assert!(s.fail(&["2", "-r", "-c", "1"]).contains("gits 2 repo list"));
    s.cli(&["-g", "2"]);
    s.cli(&["2"]);
    assert_eq!(s.git(&["config", "--local", "user.name"]), "carol");
    assert_eq!(s.git(&["config", "--global", "user.name"]), "carol");
    s.cli(&["-d2", "-y"]);
    s.add("dave");
    assert!(s.cli(&["current"]).contains("—  carol"));
    assert!(s.cli(&["-g", "current"]).contains("—  carol"));
    assert!(s.cli(&["-l", "2"]).contains("dave"));
    let data: serde_json::Value =
        serde_json::from_slice(&fs::read(s.dir().join("git-switch/accounts.json")).unwrap())
            .unwrap();
    assert_eq!(data["profiles"][1]["id"], 4);
    assert_eq!(data["next_id"], 5);
    s.cli(&["2"]);
    assert!(s.cli(&["current"]).contains("2  dave"));
}
#[test]
fn legacy_profile_local_global_and_reset() {
    let s = Sandbox::new();
    let dir = s.dir().join("git-switch");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("accounts.json"),r#"{"next_id":2,"profiles":[{"id":1,"name":"Base","account":"base","mode":"existing","email":"b@example.org","note":"","protocol":"https","provider":"github","host":"github.com"}]}"#).unwrap();
    s.add("local");
    s.add("third");
    s.git(&["config", "--global", "user.name", "original"]);
    s.cli(&["-g", "1"]);
    s.repo("https://github.com/org/demo.git");
    s.git(&["config", "user.email", "original@example.org"]);
    s.cli(&["2"]);
    s.cli(&["-g", "3"]);
    assert!(s
        .git(&["var", "GIT_AUTHOR_IDENT"])
        .contains("local <local@example.org>"));
    assert_eq!(
        s.git(&[
            "config",
            "--get-urlmatch",
            "credential.username",
            "https://github.com/a"
        ]),
        "local"
    );
    assert!(s.cli(&["current"]).contains("local"));
    assert!(s.cli(&["-g", "current"]).contains("third"));
    s.git(&["config", "custom.untouched", "ok"]);
    s.cli(&["reset"]);
    assert_eq!(s.git(&["config", "user.name"]), "third");
    assert_eq!(s.git(&["config", "user.email"]), "original@example.org");
    assert_eq!(s.git(&["config", "custom.untouched"]), "ok");
    s.cli(&["-g", "reset"]);
    assert_eq!(s.git(&["config", "--global", "user.name"]), "original");
}
#[test]
fn ssh_switch_resets_both_urls() {
    let s = Sandbox::new();
    s.add("web");
    s.ssh();
    let orig = "https://old@github.com/org/project.git";
    s.repo(orig);
    s.git(&[
        "remote",
        "set-url",
        "--push",
        "origin",
        "https://github.com/org/other.git",
    ]);
    s.cli(&["2", "-y"]);
    assert_eq!(
        s.git(&["remote", "get-url", "origin"]),
        "git@github.com:org/project.git"
    );
    assert_eq!(
        s.git(&["remote", "get-url", "--push", "origin"]),
        "git@github.com:org/other.git"
    );
    s.cli(&["1", "-y"]);
    assert_eq!(
        s.git(&["remote", "get-url", "origin"]),
        "https://github.com/org/project.git"
    );
    s.cli(&["reset", "-y"]);
    assert_eq!(s.git(&["remote", "get-url", "origin"]), orig);
}
#[test]
fn reject_wrong_host_secret_url_and_external_changes() {
    let s = Sandbox::new();
    s.add("alice");
    s.repo("https://gitlab.com/other/demo.git");
    s.fail(&["1", "-y"]);
    s.git(&[
        "remote",
        "set-url",
        "origin",
        "https://u:dummy@github.com/demo.git",
    ]);
    assert!(!s.fail(&["1", "-y"]).contains("dummy"));
    s.git(&[
        "remote",
        "set-url",
        "origin",
        "https://github.com/team/demo.git",
    ]);
    let file = s.dir().join(".git/config");
    let snapshot = fs::read(&file).unwrap();
    let lock = s.dir().join(".git/config.lock");
    fs::write(&lock, "busy").unwrap();
    s.fail(&["1"]);
    assert_eq!(fs::read(&file).unwrap(), snapshot);
    fs::remove_file(lock).unwrap();
    s.cli(&["1"]);
    s.git(&["config", "user.name", "manual"]);
    s.fail(&["reset", "-y"]);
    assert_eq!(s.git(&["config", "user.name"]), "manual");
}
#[test]
fn invalid_or_missing_repo_cache_never_clones() {
    let s = Sandbox::new();
    s.add("bob");
    assert!(s.fail(&["1", "repo", "clone", "1"]).contains("repo list"));
    assert_eq!(
        s.fail(&["1", "-r", "-c", "1"]),
        s.fail(&["1", "repo", "clone", "1"])
    );
    s.fail(&["1", "-r", "--api-port", "443"]);
}
#[cfg(unix)]
#[test]
fn browser_uses_scoped_mock_gcm_without_persisting_password() {
    let s = Sandbox::new();
    s.executable(
        "git-credential-manager",
        r#"cat >/dev/null
echo "$1 $GCM_NAMESPACE $GCM_PROVIDER" >> "$HOME/log"
if test "$1" = get; then
  case "$GCM_PROVIDER" in gitlab) echo username=oauth2;; *) echo username=alice;; esac
  echo password=simulated
fi"#,
    );
    for provider in ["github", "gitlab", "bitbucket", "azure"] {
        s.cli(&[
            "add",
            "--mode",
            "browser",
            "--provider",
            provider,
            "--account",
            "alice",
            "--org",
            "team",
            "--email",
            "a@example.org",
        ]);
    }
    s.repo("https://github.com/team/demo.git");
    s.cli(&["1"]);
    let cfg = fs::read_to_string(s.dir().join(".git/config")).unwrap();
    assert!(cfg.contains("GCM_NAMESPACE=git-switch-") && !cfg.contains("simulated"));
    assert!(
        !fs::read_to_string(s.dir().join("git-switch/accounts.json"))
            .unwrap()
            .contains("simulated")
    );
    s.cli(&["-d1", "-y"]);
    let log = fs::read_to_string(s.dir().join("log")).unwrap();
    assert_eq!(log.lines().count(), 9);
    assert!(log.contains("azure-repos") && log.contains("erase git-switch-"));
}
#[cfg(unix)]
#[test]
fn ssh_clone_binds_and_filters_other_hosts() {
    let s = Sandbox::new();
    s.git(&["init", "-q", "--bare", "demo.git"]);
    s.executable(
        "ssh",
        r#"printf "%s\n" "$@" > "$HOME/ssh.args"
case "$*" in *-G*) exit 0;; esac
exec git upload-pack "$HOME/demo.git""#,
    );
    s.ssh();
    s.cli(&["1", "-c", "git@github.com:org/demo.git", "copy"]);
    assert!(s.dir().join("copy/.git").is_dir());
    assert!(fs::read_to_string(s.dir().join("ssh.args"))
        .unwrap()
        .contains("private key's copy"));
    assert_eq!(
        s.git(&["-C", "copy", "config", "--local", "user.name"]),
        "alice"
    );
    s.cli(&["-g", "1"]);
    s.git(&["ls-remote", "git@other.example.org:org/demo.git"]);
    assert!(!fs::read_to_string(s.dir().join("ssh.args"))
        .unwrap()
        .contains("private key's copy"));
}

#[test]
fn hosted_skips_address_self_hosted_prompts() {
    let s = Sandbox::new();
    s.default_key();
    let hosted = s.invoke(GITS, &["-a"], "1\n1\n2\nalice\n\na@b\n\n\n\n", true);
    assert!(hosted.contains("github.com") && !hosted.contains("仓库服务器"));
    let custom = s.invoke(
        GITS,
        &["add"],
        "4\n2\ngit.example.org\n2\nbob\n\nb@c\n\n\n\n",
        true,
    );
    assert!(custom.contains("仓库服务器") && custom.contains("git.example.org"));
    let rows = s.cli(&["list"]);
    assert!(rows.contains("alice") && rows.contains("bob"));
}

#[cfg(unix)]
#[test]
fn browser_starts_without_username_then_collects_commit_metadata() {
    let s = Sandbox::new();
    s.executable(
        "git-credential-manager",
        r#"data=$(cat)
if [ "$1" = get ]; then
    case "$data" in *username=*) exit 1;; esac
    echo username=alice
    echo password=simulated
elif [ "$1" = store ]; then
    case "$data" in *username=alice*) exit 0;; *) exit 1;; esac
fi"#,
    );
    let out = s.invoke(
        GITS,
        &["add"],
        "1\n2\n127.0.0.1:1\n4\nAlice\nme@example.org\nwork\n",
        true,
    );
    assert!(
        out.contains("Esc")
            && out.contains("alice")
            && !out.contains("账号 >")
            && !out.contains("simulated")
    );
    assert!(s.cli(&["-l"]).contains("Alice"));
    let json = fs::read_to_string(s.dir().join("git-switch/accounts.json")).unwrap();
    assert!(json.contains("me@example.org") && !json.contains("simulated"));
}

#[test]
fn get_is_read_only_redacts_helpers_and_separates_global_projects() {
    let s = Sandbox::new();
    s.add("alice");
    s.add("bob");
    s.git(&[
        "config",
        "--global",
        "credential.helper",
        "!do-not-run secret-example",
    ]);
    s.cli(&["-g", "1"]);
    let workspace = s.dir().join("WorkSpace");
    for name in [
        "inherited",
        "manual",
        "nested/example",
        "git",
        "git-switch",
        "other-copy",
    ] {
        let dir = workspace.join(name);
        fs::create_dir_all(&dir).unwrap();
        s.git(&["init", "-q", dir.to_str().unwrap()]);
    }
    s.git(&[
        "-C",
        "WorkSpace/other-copy",
        "remote",
        "add",
        "origin",
        "https://github.com/FischelChern/git-switch.git",
    ]);
    s.git(&[
        "-C",
        "WorkSpace/manual",
        "config",
        "user.name",
        "manual identity",
    ]);
    s.git(&[
        "-C",
        "WorkSpace/nested/example",
        "remote",
        "add",
        "origin",
        "https://github.com/org/test.git",
    ]);
    let cmd = |args: &[&str]| {
        let out = s
            .command(GITS)
            .current_dir(workspace.join("nested/example"))
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    cmd(&["2"]);
    let before = fs::read(s.dir().join(".gitconfig")).unwrap();
    let report = s.cli(&["get"]);
    assert_eq!(s.cli(&["-g"]), report);
    assert_eq!(before, fs::read(s.dir().join(".gitconfig")).unwrap());
    assert!(report.contains("manual identity") && report.contains("GitHub"));
    assert!(!report.contains("secret-example") && !report.contains("do-not-run"));
    assert!(!report.contains("other-copy") && !report.contains("git-switch"));
    let local = s.cli(&["-l", "2"]);
    assert!(
        local.contains("example") && local.contains("当前仓库") && !local.contains("inherited")
    );
    let all = s.cli(&["list", "1"]);
    assert!(
        all.contains("inherited")
            && all.contains("全局默认")
            && !all.contains("nested")
            && !all.contains("manual")
    );
    cmd(&["reset"]);
    assert!(s.cli(&["-l", "1"]).contains("nested"));
    assert!(!s.cli(&["-l", "2"]).contains("nested"));
}

#[test]
fn outside_workspace_remembers_local_binding_and_discards_stale_locations() {
    let s = Sandbox::new();
    s.add("foo");
    s.add("bar");
    s.git(&["init", "-q", "project with spaces"]);
    let dir = s.dir().join("project with spaces");
    let apply = |id: &str| {
        let out = s
            .command(GITS)
            .current_dir(&dir)
            .args([id, "-y"])
            .output()
            .unwrap();
        assert!(out.status.success());
    };
    apply("1");
    assert!(s.cli(&["-l", "1"]).contains("project with spaces"));
    apply("2");
    assert!(!s.cli(&["-l", "1"]).contains("project with spaces"));
    assert!(s.cli(&["-l", "2"]).contains("project with spaces"));
    fs::rename(dir, s.dir().join("moved")).unwrap();
    assert!(!s.cli(&["-l", "2"]).contains("project with spaces"));
}

#[test]
fn auto_import_uses_host_helpers_deduplicates_and_keeps_notes() {
    let s = Sandbox::new();
    s.git(&["config", "--global", "user.name", "Global"]);
    s.git(&["config", "--global", "user.email", "global@example.org"]);
    s.git(&["config", "--global", "credential.helper", "osxkeychain"]);
    s.git(&[
        "config",
        "--global",
        "credential.https://github.com.helper",
        "!gh auth git-credential",
    ]);
    s.git(&[
        "config",
        "--global",
        "credential.https://github.com.username",
        "octo",
    ]);
    for (dir, domain) in [
        ("Projects/a", "github.com"),
        ("Projects/b", "github.com"),
        ("WorkSpace/c", "gitee.com"),
    ] {
        fs::create_dir_all(s.dir().join(dir)).unwrap();
        s.git(&["init", "-q", dir]);
        s.git(&[
            "-C",
            dir,
            "remote",
            "add",
            "origin",
            &format!("https://{domain}/org/demo.git"),
        ]);
        s.git(&["-C", dir, "config", "user.name", "Alice"]);
        s.git(&["-C", dir, "config", "user.email", "alice@example.org"]);
    }
    let summary = s.cli(&["-g"]);
    assert!(summary
        .lines()
        .any(|line| line.contains("Gitee") && line.contains("osxkeychain")));
    assert!(summary
        .lines()
        .any(|line| line.contains("GitHub") && line.contains("GitHub CLI")));
    let list = s.cli(&["list"]);
    assert_eq!(list.lines().count(), 4);
    assert!(list.contains("octo") && list.contains("待确认"));
    let id = |key: &str| {
        list.lines()
            .find(|line| line.contains(key))
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
    };
    assert!(s.cli(&["-l", id("GitHub")]).contains("(2)"));
    assert!(s.fail(&["-g", id("Gitee")]).contains("gits -u"));
    s.cli(&[
        "-u",
        id("Gitee"),
        "--mode",
        "existing",
        "--account",
        "alice",
    ]);
    assert!(s.cli(&["-l", id("Gitee")]).contains("已有 Git 凭证"));
    s.cli(&["-u", id("GitHub"), "--note", "manual note"]);
    s.cli(&["get"]);
    let updated = s.cli(&["-l"]);
    assert!(updated.contains("manual note"));
    assert_eq!(updated.lines().count(), 4);
    assert!(!updated.contains("alice@example.org"));
}

#[test]
fn every_platform_has_fixed_numbers_and_correct_address_order() {
    for id in 1..=11 {
        let s = Sandbox::new();
        s.default_key();
        let hosted = matches!(id, 1 | 2 | 3 | 4 | 5 | 8 | 10);
        let custom = matches!(id, 6 | 11);
        let mut answers = format!("{id}\n");
        if hosted {
            answers.push_str("1\n");
        }
        if custom {
            answers.push_str("git.example.org\n");
        }
        answers.push_str("2\nalice\n\na@b\n\n\n\n");
        let output = s.invoke(GITS, &["add"], &answers, true);
        assert_eq!(
            output.contains("官方托管") || output.contains("Codeberg"),
            hosted
        );
        assert_eq!(output.contains("仓库服务器"), custom);
        for title in [
            if id == 1 {
                "1. 已有 Git 凭证"
            } else {
                "1. 账号密码\n"
            },
            "2. SSH 私钥",
            "3. 令牌",
            "4. 浏览器授权",
            if id == 1 {
                "认证方式 [3]"
            } else {
                "认证方式 [1]"
            },
        ] {
            assert!(output.contains(title), "{id} {output}");
        }
        assert_eq!(output.contains("已有 Git 凭证"), id <= 3);
        assert_eq!(output.contains("账号密码"), id != 1);
        if hosted {
            let custom = s.invoke(
                GITS,
                &["add"],
                &format!("{id}\n2\nhttps://git.example.org:8443/team\n2\nalice\n\na@b\n\n\n\n"),
                true,
            );
            assert!(custom.find("仓库服务器").unwrap() < custom.find("认证方式").unwrap());
            let db = fs::read_to_string(s.dir().join("git-switch/accounts.json")).unwrap();
            assert!(db.contains("https://git.example.org:8443/team"));
        }
    }
}
#[test]
fn native_gitee_browser_option_is_limited_to_the_official_host() {
    let s = Sandbox::new();
    let official = s.invoke(GITS, &["-a"], "2\n1\n99\n", false);
    assert!(official.contains("4. 浏览器授权 · Gitee OAuth"));
    let alias = s.invoke(GITS, &["-a"], "2\n2\nhttps://gitee.com\n99\n", false);
    assert!(alias.contains("4. 浏览器授权 · Gitee OAuth"));
    let hosted = s.invoke(
        GITS,
        &["-a"],
        "2\n2\nhttps://gitee.example.org\n99\n",
        false,
    );
    assert!(!hosted.contains("Gitee OAuth") && hosted.contains("4. 浏览器授权"));
    let err = s.fail(&[
        "add",
        "--provider",
        "gitee",
        "--mode",
        "browser",
        "--account",
        "invalid/user",
    ]);
    assert!(!err.contains("oauthClientId") && !err.contains("正在通过浏览器"));
    assert!(!s.dir().join("git-switch/accounts.json").exists());
}
#[test]
fn generic_browser_auth_never_falls_back_to_a_password() {
    let s = Sandbox::new();
    let out = s.invoke(GITS, &["-a"], "2\n2\nhttps://gitee.example.org\n4\n", false);
    assert!(out.contains("oauthClientId") && !out.contains("账号 >"));
    assert!(!s.dir().join("git-switch/accounts.json").exists());
}
#[cfg(unix)]
#[test]
fn generic_oauth_respects_host_specific_configuration() {
    let s = Sandbox::new();
    s.executable(
        "git-credential-manager",
        r#"cat >/dev/null
test "$GCM_PROVIDER" = generic || exit 1
if test "$1" = get; then echo username=alice; echo password=simulated; fi"#,
    );
    for key in [
        "oauthClientId",
        "oauthTokenEndpoint",
        "oauthAuthorizeEndpoint",
    ] {
        s.git(&[
            "config",
            "--global",
            &format!("credential.https://127.0.0.1:1.{key}"),
            "configured",
        ]);
    }
    let out = s.invoke(
        GITS,
        &["-a"],
        "2\n2\nhttps://127.0.0.1:1\n4\nAlice\na@b\n\n",
        true,
    );
    assert!(out.contains("alice") && !out.contains("simulated"));
    assert!(
        !fs::read_to_string(s.dir().join("git-switch/accounts.json"))
            .unwrap()
            .contains("simulated")
    );
}

#[cfg(unix)]
#[test]
fn gitee_native_git_helper_returns_only_access_for_matching_account() {
    let s = Sandbox::new();
    let folder = s.dir().join("git-switch");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("accounts.json");
    let db = serde_json::json!({
        "next_id": 8, "separate_auth":true, "gitee_oauth_ids":[7],
        "profiles":[{"id":7, "name":"Alice", "account":"alice","email":"a@example.org",
            "note":"","mode":"browser","provider":"gitee","host":"gitee.com","protocol":"https"}]
    });
    fs::write(&path, serde_json::to_vec(&db).unwrap()).unwrap();
    s.executable("git-credential-manager",r#"cat >/dev/null
test "$GCM_INTERACTIVE" = false || exit 1
test "$GCM_PROVIDER" = generic || exit 1
echo "$1" >> "$HOME/events"
if test "$1" = get; then
  echo username=alice
  printf 'password={"access_token":"fixture-access","refresh_token":"fixture-refresh","expires_in":3600,"created_at":%s}\n' "$(date +%s)"
fi"#);
    s.repo("https://gitee.com/group/example.git");
    s.cli(&["-u1", "--note", "new note"]);
    assert!(!s.dir().join("events").exists());
    s.cli(&["1"]);
    let config = fs::read_to_string(s.dir().join(".git/config")).unwrap();
    let accounts = fs::read_to_string(&path).unwrap();
    assert!(accounts.contains("gitee_oauth_ids") && accounts.contains("new note"));
    assert!(
        config.contains("__gitee-credential 7") && config.contains("GCM_NAMESPACE=git-switch-")
    );
    for field in [
        "fixture-access",
        "fixture-refresh",
        "oauthClientId",
        "oauthTokenEndpoint",
        "client_secret",
    ] {
        assert!(!accounts.contains(field) && !config.contains(field));
    }
    let out = s.invoke(
        "git",
        &["credential", "fill"],
        "protocol=https\nhost=gitee.com\n\n",
        true,
    );
    assert!(out.contains("username=alice") && out.contains("password=fixture-access"));
    assert!(!out.contains("fixture-refresh"));
    // 手工附加第二个助手，也不应在账号不匹配时回退。
    s.git(&[
        "config",
        "--add",
        "credential.https://gitee.com.helper",
        "!echo password=fixture-fallback",
    ]);
    for input in [
        "protocol=https\nhost=gitee.com\nusername=bob\n\n",
        "protocol=https\nhost=other.example.org\n\n",
        "protocol=http\nhost=gitee.com\n\n",
    ] {
        let out = s.invoke("git", &["credential", "fill"], input, false);
        assert!(!out.contains("fixture-"));
    }
    let out = s.invoke(
        GITS,
        &["__gitee-credential", "7", "get"],
        "protocol=https\nhost=gitee.com\n\n",
        false,
    );
    assert!(!out.contains("fixture-") && out.contains("quit=true"));
    let oversized = s.invoke(
        GITS,
        &["__gitee-credential", "7", "get"],
        &"x".repeat(16_385),
        false,
    );
    assert!(oversized.contains("quit=true"));
    assert_eq!(fs::read_to_string(s.dir().join("events")).unwrap(), "get\n");
    s.cli(&["-d1", "-y"]);
    assert_eq!(
        fs::read_to_string(s.dir().join("events")).unwrap(),
        "get\nerase\n"
    );
    assert!(!fs::read_to_string(&path)
        .unwrap()
        .contains("gitee_oauth_ids"));
}
