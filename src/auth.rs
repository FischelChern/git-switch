use crate::{
    git::{self, Config},
    i18n::t,
    profile::{config_dir, home, remove, Profile},
    ui,
};
use anyhow::{anyhow, ensure, Result};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env,
    io::{self, IsTerminal, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

mod api;
pub(crate) mod gitee;
pub use api::{ApiToken, TokenRequest};

type Secret = Zeroizing<String>;
fn manager() -> Result<PathBuf> {
    let exe = if cfg!(windows) {
        "git-credential-manager.exe"
    } else {
        "git-credential-manager"
    };
    let mut dirs: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .collect();
    if let Ok(out) = Command::new("git").arg("--exec-path").output() {
        if out.status.success() {
            dirs.push(PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()));
        }
    }
    dirs.push(home().join(".local/share/git-switch/gcm"));
    if cfg!(windows) {
        if let Some(path) = dirs
            .iter()
            .find(|d| d.join("git.exe").is_file())
            .and_then(|p| p.parent())
            .map(Path::to_path_buf)
        {
            for dir in ["mingw64/bin", "mingw32/bin", "clangarm64/bin"] {
                dirs.push(path.join(dir));
            }
        }
    }
    dirs.into_iter()
        .map(|d| d.join(exe))
        .find(|p| p.is_absolute() && p.is_file())
        .ok_or_else(|| anyhow!("{}", t("need_gcm")))
}

pub fn require_manager() -> Result<()> {
    manager().map(|_| ())
}

fn digest(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))[..24].into()
}

pub fn namespace(p: &Profile) -> String {
    // 旧密码保留原来的凭证库位置，明确选择的令牌使用独立位置。
    let slot = match p.mode.as_str() {
        "browser" if p.gitee_oauth => "gitee-oauth-v1",
        "password" => "token",
        "token" => "access-token",
        mode => mode,
    };
    let scope = format!(
        "{}|{}|{}|{}|{}|{}",
        p.id,
        slot,
        p.provider,
        p.org,
        p.url(),
        p.account
    );
    let scope = if p.web_base.is_empty() {
        scope
    } else {
        format!("{scope}|{}", p.web_base)
    };
    format!("git-switch-{}", digest(&scope))
}

fn posix(path: &Path) -> String {
    let path = path.to_string_lossy();
    if cfg!(windows) {
        path.trim_start_matches(r"\\?\").replace('\\', "/")
    } else {
        path.into_owned()
    }
}
fn azure_config(p: &Profile) -> PathBuf {
    config_dir().join(format!(
        "{}.gitconfig",
        namespace(p).trim_start_matches("git-switch-")
    ))
}
fn manager_env(p: &Profile) -> BTreeMap<String, String> {
    let store = match env::consts::OS {
        "macos" => "keychain",
        "windows" => "wincredman",
        _ => "secretservice",
    };
    let provider = match (p.mode.as_str(), p.provider.as_str()) {
        ("password" | "token", _) => "generic",
        ("browser", _) if p.generic_oauth() => "generic",
        ("browser", "azure") => "azure-repos",
        (_, v) => v,
    };
    let mut vars = BTreeMap::from([
        ("GCM_NAMESPACE".into(), namespace(p)),
        ("GCM_CREDENTIAL_STORE".into(), store.into()),
        ("GCM_PROVIDER".into(), provider.into()),
    ]);
    if p.protocol == "http" {
        vars.insert("GCM_ALLOW_UNSAFE_REMOTES".into(), "true".into());
    }
    if p.mode == "browser" && !p.generic_oauth() {
        match p.provider.as_str() {
            "azure" => {
                for (k, v) in [
                    ("GCM_MSAUTH_FLOW", "system"),
                    ("GCM_MSAUTH_USEBROKER", "false"),
                    ("GCM_AZREPOS_CREDENTIALTYPE", "oauth"),
                ] {
                    vars.insert(k.into(), v.into());
                }
                vars.insert("GIT_CONFIG_GLOBAL".into(), posix(&azure_config(p)));
            }
            "bitbucket" => {
                vars.insert("GCM_BITBUCKET_AUTHMODES".into(), "oauth".into());
            }
            _ => {
                vars.insert(
                    format!("GCM_{}_AUTHMODES", p.provider.to_uppercase()),
                    "browser".into(),
                );
            }
        }
    }
    vars
}

fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
// 仅通用 OAuth 需要读取 Git 中的应用配置。
fn oauth_ready(p: &Profile) -> Result<()> {
    if p.mode != "browser" || p.gitee_oauth {
        return Ok(());
    }
    let configured = |key: &str| {
        Command::new("git")
            .current_dir(home())
            .args([
                "config",
                "--get-urlmatch",
                &format!("credential.{key}"),
                &p.url(),
            ])
            .output()
            .is_ok_and(|o| o.status.success() && o.stdout.iter().any(|c| !c.is_ascii_whitespace()))
    };
    if p.generic_oauth() {
        ensure!(
            [
                "oauthClientId",
                "oauthAuthorizeEndpoint",
                "oauthTokenEndpoint"
            ]
            .iter()
            .all(|k| configured(k)),
            "{}",
            tr!("oauth_setup", p.host.as_str())
        );
    } else if p.provider == "gitlab" && p.host != "gitlab.com" {
        ensure!(
            configured("gitLabDevClientId"),
            "{}",
            tr!("gitlab_setup", p.host.as_str())
        );
    }
    Ok(())
}
fn helper(p: &Profile) -> Result<String> {
    oauth_ready(p)?;
    if p.gitee_oauth {
        return Ok(format!(
            "!env GCM_NAMESPACE={} {} __gitee-credential {}",
            namespace(p),
            quote(&posix(&env::current_exe()?)),
            p.id
        ));
    }
    let mut args = vec!["!env".to_string()];
    for (key, val) in manager_env(p) {
        args.push(quote(&format!("{key}={val}")));
    }
    args.push(quote(&posix(&manager()?)));
    Ok(args.join(" "))
}

fn secret(prompt: &str) -> Result<Secret> {
    ensure!(io::stdin().is_terminal(), "{}", t("need_terminal"));
    loop {
        let input = crate::input::read(t(prompt), true)?;
        if !input.is_empty() && !input.contains(['\0', '\n', '\r']) {
            return Ok(input);
        }
        ui::warning(t("bad_secret"));
    }
}

// 必须在出错或取消时结束本次子进程。不要中止同一终端里的其他 Git 操作。
fn wait(child: &mut Child, browser: bool) -> Result<ExitStatus> {
    let interactive = browser && io::stdin().is_terminal();
    let _terminal = if interactive {
        Some(crate::menu::raw()?)
    } else {
        None
    };
    let deadline = Instant::now() + Duration::from_secs(if browser { 300 } else { 60 });
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        ensure!(Instant::now() < deadline, "{}", t("timeout"));
        pause(interactive)?;
    }
}
fn pause(interactive: bool) -> Result<()> {
    use crossterm::event::{self, Event, KeyEventKind};
    let delay = Duration::from_millis(75);
    if !interactive {
        thread::sleep(delay);
    } else if event::poll(delay)? {
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Release {
                crate::input::navigation(key)?;
            }
        }
    }
    Ok(())
}

fn collect(mut child: Child, browser: bool) -> Result<Zeroizing<Vec<u8>>> {
    let pipe = child.stdout.take().unwrap();
    let reader = thread::spawn(move || {
        let mut bytes = Zeroizing::new(Vec::new());
        pipe.take(1024 * 1024).read_to_end(&mut bytes)?;
        io::Result::Ok(bytes)
    });
    let status = match wait(&mut child, browser) {
        Ok(status) => status,
        Err(err) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(err);
        }
    };
    let bytes = reader
        .join()
        .map_err(|_| anyhow!("{}", t("helper_error")))??;
    ensure!(status.success(), "{}", t("helper_error"));
    Ok(bytes)
}

// Git credential 协议通过标准输入输出传递凭证，禁止写入命令参数和错误消息。
fn invoke(p: &Profile, op: &str, password: Option<&str>) -> Result<(String, Secret)> {
    ensure!(p.managed(), "{}", t("bad_mode"));
    invoke_scoped(p, op, password, None)
}

// 仅在用户确认已保存的 Git 凭证为令牌后执行。仅获取，不 approve 或 reject。
fn confirmed_git_token(p: &Profile) -> Result<Secret> {
    ensure!(p.can_confirm_token(), "{}", t("bad_mode"));
    if p.mode != "existing" {
        return Ok(invoke(p, "get", None)?.1);
    }
    let mut fill = Command::new("git");
    fill.current_dir(home())
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_ASKPASS")
        .env_remove("SSH_ASKPASS")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GCM_TRACE", "0")
        .env("GCM_TRACE_SECRETS", "0");
    if let Some(helpers) = git::existing_helpers(p, None)? {
        for helper in helpers {
            fill.arg("-c")
                .arg(format!("credential.{}.helper={helper}", p.url()));
        }
    }
    fill.args(["-c", "credential.interactive=false", "credential", "fill"]);
    Ok(exchange(&mut fill, p, "get", None, &p.protocol, false)?.1)
}

fn invoke_scoped(
    p: &Profile,
    op: &str,
    password: Option<&str>,
    api_scope: Option<&str>,
) -> Result<(String, Secret)> {
    let browser = api_scope.is_none() && op == "get" && p.mode == "browser" && !p.gitee_oauth;
    let mut vars = manager_env(p);
    if let Some(scope) = api_scope {
        vars.insert(
            "GCM_NAMESPACE".into(),
            format!("{}-api-{scope}", namespace(p)),
        );
        vars.insert("GCM_PROVIDER".into(), "generic".into());
    }
    let mut command = Command::new(manager()?);
    if p.gitee_oauth {
        for key in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_COMMON_DIR",
            "GIT_ASKPASS",
            "SSH_ASKPASS",
        ] {
            command.env_remove(key);
        }
        command.env("GIT_TERMINAL_PROMPT", "0");
    }
    command
        .arg(op)
        .envs(vars)
        .env("GCM_INTERACTIVE", if browser { "true" } else { "false" })
        .env("GCM_TRACE", "0")
        .env("GCM_TRACE_SECRETS", "0");
    let protocol = if api_scope.is_some() && p.protocol == "ssh" {
        "https"
    } else {
        &p.protocol
    };
    exchange(&mut command, p, op, password, protocol, browser)
}

fn exchange(
    command: &mut Command,
    p: &Profile,
    op: &str,
    password: Option<&str>,
    protocol: &str,
    browser: bool,
) -> Result<(String, Secret)> {
    let mut child = command
        .current_dir(home())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    {
        let mut input = child.stdin.take().unwrap();
        writeln!(input, "protocol={protocol}\nhost={}", p.host)?;
        if !p.org.is_empty() {
            writeln!(input, "path={}/", p.org)?;
        }
        if !p.account.is_empty() {
            writeln!(input, "username={}", p.login_name())?;
        }
        if let Some(value) = password {
            writeln!(input, "password={value}")?;
        }
        writeln!(input)?;
    }
    let bytes = collect(child, browser)?;
    if op != "get" {
        return Ok((String::new(), Zeroizing::new(String::new())));
    }
    let response = std::str::from_utf8(&bytes).map_err(|_| anyhow!("{}", t("helper_error")))?;
    let user = response
        .lines()
        .find_map(|l| l.strip_prefix("username="))
        .unwrap_or_default();
    ensure!(
        p.account.is_empty() || user.eq_ignore_ascii_case(p.login_name()),
        "{}",
        t("wrong_account")
    );
    let pass = response
        .lines()
        .find_map(|l| l.strip_prefix("password="))
        .unwrap_or_default();
    ensure!(
        !pass.is_empty() && !pass.contains(['\r', '\0']),
        "{}",
        t("need_api")
    );
    Ok((user.to_string(), Zeroizing::new(pass.into())))
}
pub struct Grant {
    password: Secret,
}
impl Grant {
    pub fn store(&self, p: &Profile) -> Result<()> {
        let _guard = gitee::lock(p)?;
        invoke(p, "store", Some(&self.password))?;
        Ok(())
    }
    // 新凭证槽写入后档案落盘失败，只清理由这次操作写入且未被替换的授权。
    pub fn rollback_new(&self, p: &Profile) -> Result<()> {
        ensure!(p.gitee_oauth, "{}", t("bad_mode"));
        let _guard = gitee::lock(p)?;
        let (_, current) = invoke(p, "get", None)?;
        if current == self.password {
            invoke(p, "erase", None)?;
        }
        Ok(())
    }
}

fn public_field(data: &serde_json::Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .filter_map(|k| data[*k].as_str())
        .find(|s| !s.trim().is_empty() && !s.contains(char::is_control) && s.len() <= 512)
        .map(str::to_owned)
}
fn identity(p: &Profile, secret: &str) -> Option<serde_json::Value> {
    let base = if p.web_base.is_empty() {
        p.url()
    } else {
        p.web_base.clone()
    };
    let endpoint = match (p.provider.as_str(), p.host.as_str()) {
        ("github", "github.com") => "https://api.github.com/user".into(),
        ("github", _) => format!("{base}/api/v3/user"),
        ("gitlab", _) => format!("{base}/api/v4/user"),
        ("gitee", _) => format!("{base}/api/v5/user"),
        ("gitcode", "gitcode.com") => "https://api.gitcode.com/api/v5/user".into(),
        ("gitea" | "forgejo", _) => format!("{base}/api/v1/user"),
        ("bitbucket", "bitbucket.org") => "https://api.bitbucket.org/2.0/user".into(),
        ("azure", "dev.azure.com") => {
            format!("https://dev.azure.com/{}/_apis/connectionData", p.org)
        }
        _ => return None,
    };
    let http = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("git-switch")
        .build()
        .ok()?;
    let mut data: serde_json::Value = http
        .get(endpoint)
        .bearer_auth(secret)
        .send()
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .ok()?;
    if p.provider == "azure" {
        data = data["authenticatedUser"].take();
    }
    Some(data)
}
fn fill_identity(p: &mut Profile, user: String, data: &serde_json::Value) -> Result<()> {
    let login = public_field(data, &["login", "username", "nickname"]);
    p.account = if user.is_empty()
        || p.provider == "gitlab"
        || (p.generic_oauth() && user.eq_ignore_ascii_case("oauth"))
    {
        login.unwrap_or(user)
    } else {
        user
    };
    ensure!(
        !p.account.is_empty() && !p.account.contains(char::is_control),
        "{}",
        t("wrong_account")
    );
    p.name = public_field(
        data,
        &[
            "name",
            "display_name",
            "providerDisplayName",
            "customDisplayName",
        ],
    )
    .filter(|s| !s.contains(['<', '>']))
    .unwrap_or_else(|| p.account.clone());
    p.email = public_field(data, &["email", "public_email"])
        .filter(|v| v.contains('@'))
        .unwrap_or_default();
    if p.email.is_empty() && p.account.contains('@') {
        p.email = p.account.clone();
    }
    Ok(())
}

pub fn authorize(p: &mut Profile) -> Result<Grant> {
    p.validate_connection()?;
    std::fs::create_dir_all(config_dir())?;
    if p.gitee_oauth {
        require_manager()?;
        let grant = gitee::authorize(p)?;
        ui::success(format!("{}  {} @ {}", t("account"), p.account, p.host));
        return Ok(grant);
    }
    oauth_ready(p)?;
    ui::note(tr!("waiting", p.host.as_str()));
    let (user, password) = invoke(p, "get", None)?;
    let data = identity(p, &password).unwrap_or_default();
    fill_identity(p, user, &data)?;
    ui::success(format!("{}  {} @ {}", t("account"), p.account, p.host));
    Ok(Grant { password })
}

pub fn erase(p: &Profile) -> Result<()> {
    let _guard = gitee::lock(p)?;
    for scope in &p.api_scopes {
        invoke_scoped(p, "erase", None, Some(scope))?;
    }
    if p.managed() {
        invoke(p, "erase", None)?;
    }
    if p.mode == "browser" && p.provider == "azure" {
        remove(&azure_config(p))?;
    }
    Ok(())
}
pub fn login(p: &Profile) -> Result<()> {
    ensure!(!p.gitee_oauth, "{}", t("bad_mode"));
    if p.mode == "ssh" {
        return p.check_key();
    }
    if !p.managed() {
        return Ok(());
    }
    manager()?;
    std::fs::create_dir_all(config_dir())?;
    let password = if p.mode == "browser" {
        oauth_ready(p)?;
        ui::note(tr!("waiting", p.host.as_str()));
        invoke(p, "get", None)?.1
    } else {
        secret(if p.mode == "password" {
            "hidden_password"
        } else {
            "hidden_token"
        })?
    };
    invoke(p, "store", Some(&password))?;
    Ok(())
}

pub fn config(p: &Profile) -> Result<Config> {
    let mut values = Config::new();
    if p.mode == "ssh" {
        p.check_key()?;
        let host = p.host.split(':').next().unwrap();
        let key = quote(&posix(Path::new(&p.key)));
        let script = format!(
            r#"for arg do case "$arg" in {host}|*@{host}) exec ssh -F none -o IdentitiesOnly=yes -o PreferredAuthentications=publickey -i {key} "$@";; esac; done; exec ssh "$@""#
        );
        values.insert(
            "core.sshcommand".into(),
            vec![format!("sh -c {} git-switch", quote(&script))],
        );
    } else {
        let prefix = format!("credential.{}.", p.url());
        values.insert(format!("{prefix}username"), vec![p.login_name().into()]);
        if p.managed() {
            values.insert(format!("{prefix}helper"), vec![String::new(), helper(p)?]);
            values.insert(
                format!("{prefix}usehttppath"),
                vec![(!p.org.is_empty()).to_string()],
            );
        } else if p.host == "dev.azure.com" {
            values.insert(format!("{prefix}usehttppath"), vec!["true".into()]);
        }
    }
    Ok(values)
}

#[test]
fn browser_identity_uses_public_profile() {
    let mut p:Profile=serde_json::from_value(serde_json::json!({"id":1,"account":"","name":"","email":"","note":"","provider":"github","mode":"browser","host":"github.com","protocol":"https"})).unwrap();
    fill_identity(
        &mut p,
        "alice".into(),
        &serde_json::json!({"login":"alice","name":"Alice","email":"alice@example.org"}),
    )
    .unwrap();
    assert_eq!(
        (&*p.account, &*p.name, &*p.email),
        ("alice", "Alice", "alice@example.org")
    );
    p.provider = "gitlab".into();
    fill_identity(
        &mut p,
        "oauth2".into(),
        &serde_json::json!({"username":"carol","public_email":"carol@example.org"}),
    )
    .unwrap();
    assert_eq!(
        (&*p.account, p.login_name(), &*p.email),
        ("carol", "oauth2", "carol@example.org")
    );
}
