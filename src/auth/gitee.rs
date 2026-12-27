mod browser;

use super::{fill_identity, identity, invoke, namespace, public_field, Grant, Secret};
use crate::{
    i18n::t,
    profile::{config_dir, Accounts, Profile},
};
use anyhow::{anyhow, ensure, Result};
use reqwest::{blocking::Client, redirect::Policy, StatusCode};
use serde::{Deserialize, Serialize};
use std::{
    env,
    fs::{File, OpenOptions, TryLockError},
    io::{self, BufRead, IsTerminal, Read, Write},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use url::Url;
use zeroize::{Zeroize, Zeroizing};

const HOSTED: &str = "https://www.teamcc.net";
const LOCAL: &str = "http://127.0.0.1:18783";
const GITEE_TOKEN: &str = "https://gitee.com/oauth/token";

fn failure() -> anyhow::Error {
    anyhow!("{}", t("gitee_failed"))
}

// 服务地址由发行方固定。仓库配置和运行时环境均不能指定接收凭证的地址。
fn origin(value: Option<&str>) -> Result<&str> {
    let value = value.filter(|s| !s.is_empty()).unwrap_or(HOSTED);
    ensure!(
        value == LOCAL
            || Url::parse(value).is_ok_and(
                |url| url.scheme() == "https" && url.origin().ascii_serialization() == value
            ),
        "{}",
        t("gitee_service")
    );
    Ok(value)
}

fn http(local: bool) -> Result<Client> {
    let builder = Client::builder()
        .redirect(Policy::none())
        .timeout(Duration::from_secs(20))
        .user_agent("git-switch");
    let builder = if local {
        builder.no_proxy()
    } else {
        builder.https_only(true)
    };
    builder.build().map_err(|_| failure())
}

fn now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

#[derive(Serialize, Deserialize)]
struct Tokens {
    access_token: String,
    refresh_token: String,
    expires_in: u64,
    #[serde(default)]
    created_at: u64,
    #[serde(default)]
    pending_verification: bool,
}

impl Drop for Tokens {
    fn drop(&mut self) {
        self.access_token.zeroize();
        self.refresh_token.zeroize();
    }
}

impl Tokens {
    fn valid(&self) -> bool {
        self.expires_in > 0
            && [&self.access_token, &self.refresh_token]
                .iter()
                .all(|token| {
                    !token.is_empty()
                        && token.len() <= 2048
                        && token.bytes().all(|b| b.is_ascii_graphic())
                })
    }

    fn request(client: &Client, url: &str, params: &[(&str, &str)]) -> Result<Self> {
        let response = client
            .post(url)
            .form(params)
            .send()
            .map_err(|_| failure())?;
        ensure!(response.status() == StatusCode::OK, "{}", t("gitee_failed"));
        let mut tokens: Self = response.json().map_err(|_| failure())?;
        ensure!(tokens.valid(), "{}", t("gitee_failed"));
        tokens.created_at = now()?;
        tokens.pending_verification = false;
        Ok(tokens)
    }

    fn packed(&self) -> Result<Secret> {
        Ok(Zeroizing::new(serde_json::to_string(self)?))
    }

    fn load(p: &Profile) -> Result<Self> {
        let (_, data) = invoke(p, "get", None).map_err(|_| failure())?;
        let tokens: Self = serde_json::from_str(&data).map_err(|_| failure())?;
        ensure!(tokens.valid(), "{}", t("gitee_failed"));
        Ok(tokens)
    }

    fn expired(&self, time: u64, rejected: Option<&str>) -> bool {
        rejected == Some(&self.access_token)
            || time < self.created_at
            || time.saturating_add(90) >= self.created_at.saturating_add(self.expires_in)
    }

    fn verified_user(&self, p: &Profile) -> Result<serde_json::Value> {
        let data = identity(p, &self.access_token).ok_or_else(failure)?;
        verify(p, &data)?;
        Ok(data)
    }

    // Gitee 换发后旧刷新令牌可能立即失效。先保留新令牌，身份查询中断时
    // 下次继续校验，成功前绝不把它交给 Git 或仓库接口。
    fn checked_access(
        mut self,
        rotated: bool,
        verify: impl FnOnce(&Self) -> Result<()>,
        mut save: impl FnMut(&Self) -> Result<()>,
    ) -> Result<Secret> {
        if rotated {
            self.pending_verification = true;
            save(&self)?;
        }
        if self.pending_verification {
            verify(&self)?;
            self.pending_verification = false;
            save(&self)?;
        }
        Ok(Zeroizing::new(std::mem::take(&mut self.access_token)))
    }
}

fn verify(p: &Profile, data: &serde_json::Value) -> Result<()> {
    let login = public_field(data, &["login"]).ok_or_else(failure)?;
    ensure!(
        p.account.is_empty() || p.matches_login(&login, data["email"].as_str()),
        "{}",
        t("gitee_identity")
    );
    Ok(())
}

pub(super) fn authorize(p: &mut Profile) -> Result<Grant> {
    let origin = origin(option_env!("GIT_SWITCH_GITEE_OAUTH_ORIGIN"))?;
    let client = http(origin == LOCAL)?;
    ensure!(
        client
            .get(format!("{origin}/oauth/gitee/ready"))
            .timeout(Duration::from_secs(5))
            .send()
            .is_ok_and(|r| r.status() == StatusCode::NO_CONTENT),
        "{}",
        t("gitee_service")
    );
    let code = browser::authorize(origin)?;
    let tokens = Tokens::request(
        &client,
        &format!("{origin}/oauth/gitee/token"),
        &[
            ("client_id", "git-switch"),
            ("grant_type", "authorization_code"),
            ("code", &code.ticket),
            ("code_verifier", &code.verifier),
            ("redirect_uri", &code.redirect),
        ],
    )?;
    let data = tokens.verified_user(p)?;
    fill_identity(p, String::new(), &data)?;
    Ok(Grant {
        password: tokens.packed()?,
    })
}

// Git 与 CLI 可能同时使用轮换式刷新令牌。锁文件只用于互斥，不保存凭证。
pub(super) fn lock(p: &Profile) -> Result<Option<File>> {
    if !p.gitee_oauth {
        return Ok(None);
    }
    let path = config_dir().join(format!("{}.oauth.lock", namespace(p)));
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)?;
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(Some(file)),
            Err(TryLockError::WouldBlock) => {
                ensure!(Instant::now() < deadline, "{}", tr!("busy", path.display()));
                std::thread::sleep(Duration::from_millis(75));
            }
            Err(TryLockError::Error(err)) => return Err(err.into()),
        }
    }
}

pub(super) fn access(p: &Profile, rejected: Option<&str>) -> Result<Secret> {
    ensure!(p.gitee_oauth, "{}", t("bad_mode"));
    p.validate()?;
    let _guard = lock(p)?;
    let mut tokens = Tokens::load(p)?;
    let rotated = tokens.expired(now()?, rejected);
    if rotated {
        // Gitee 的 refresh_token 接口无需应用密钥，直接向官方刷新。
        tokens = Tokens::request(
            &http(false)?,
            GITEE_TOKEN,
            &[
                ("grant_type", "refresh_token"),
                ("refresh_token", &tokens.refresh_token),
            ],
        )?;
    }
    tokens.checked_access(
        rotated,
        |current| current.verified_user(p).map(|_| ()),
        |current| invoke(p, "store", Some(&current.packed()?)).map(|_| ()),
    )
}

fn matches_request(p: &Profile, input: &str) -> bool {
    let mut protocol = None;
    let mut host = None;
    let mut user = None;
    for line in input.lines().take_while(|l| !l.is_empty()) {
        match line.split_once('=') {
            Some(("protocol", value)) if protocol.is_none() => protocol = Some(value),
            Some(("host", value)) if host.is_none() => host = Some(value),
            Some(("username", value)) if user.is_none() => user = Some(value),
            Some(("protocol" | "host" | "username" | "url", _)) | None => return false,
            _ => (),
        }
    }
    protocol == Some("https")
        && host == Some("gitee.com")
        && user.is_none_or(|s| s.eq_ignore_ascii_case(&p.account))
}

fn read_request() -> Result<Secret> {
    let mut input = Zeroizing::new(String::new());
    let mut stdin = io::stdin().lock().take(16_385);
    loop {
        let n = stdin.read_line(&mut input)?;
        ensure!(input.len() <= 16_384, "{}", t("bad_field"));
        if n == 0 || input.ends_with("\n\n") || input.ends_with("\r\n\r\n") {
            break;
        }
    }
    Ok(input)
}

// Git 的凭证协议只返回当前 access_token。store/erase 绝不能用 Git 的单个密码覆盖授权包。
pub(crate) fn credential(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 2 && !io::stdin().is_terminal() && !io::stdout().is_terminal(),
        "{}",
        t("bad_mode")
    );
    match args[1].as_str() {
        "store" | "erase" => read_request().map(|_| ()),
        // 读取、身份或凭证无效时停止认证，禁止回退到密码或其他助手。
        "get" => read_request()
            .and_then(|input| send_credential(&args[0], &input))
            .inspect_err(|_| {
                let _ = writeln!(io::stdout().lock(), "quit=true\n");
            }),
        _ => anyhow::bail!("{}", t("bad_mode")),
    }
}

fn send_credential(id: &str, input: &str) -> Result<()> {
    let db = Accounts::load()?;
    let p = db
        .profiles
        .iter()
        .find(|p| p.gitee_oauth && p.id.to_string() == id)
        .ok_or_else(|| anyhow!("{}", t("unknown_id")))?;
    ensure!(
        env::var("GCM_NAMESPACE").is_ok_and(|s| s == namespace(p)) && matches_request(p, input),
        "{}",
        t("wrong_account")
    );
    let token = access(p, None)?;
    writeln!(
        io::stdout().lock(),
        "username={}\npassword={}\n",
        p.account,
        token.as_str()
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> Profile {
        let mut p: Profile = serde_json::from_value(json!({
            "id":1, "account":"alice", "name":"Alice", "email":"alice@example.org", "note":"",
            "mode":"browser", "provider":"gitee", "protocol":"https", "host":"gitee.com"
        }))
        .unwrap();
        p.gitee_oauth = true;
        p
    }

    #[test]
    fn trusted_broker_origins_only() {
        assert_eq!(origin(None).unwrap(), "https://www.teamcc.net");
        assert_eq!(origin(Some("")).unwrap(), "https://www.teamcc.net");
        assert_eq!(origin(Some(LOCAL)).unwrap(), LOCAL);
        assert_eq!(
            origin(Some("https://login.example.org")).unwrap(),
            "https://login.example.org"
        );
        for url in [
            "http://bad.example.org",
            "http://127.0.0.1:8080",
            "https://me@bad.example.org",
            "https://example.org/path",
            "https://example.org?next=bad",
        ] {
            assert!(origin(Some(url)).is_err());
        }
    }

    #[test]
    fn login_identity_and_credential_target_must_match() {
        let p = sample();
        assert!(verify(&p, &json!({"login":"Alice"})).is_ok());
        assert!(verify(&p, &json!({"login":"bob"})).is_err());
        assert!(verify(&p, &json!({"nickname":"alice"})).is_err());
        let mut email = p.clone();
        email.account = "A@example.org".to_owned();
        assert!(verify(&email, &json!({"login":"alice", "email":"a@example.org"})).is_ok());
        assert!(verify(&email, &json!({"login":"alice"})).is_err());
        assert!(verify(&email, &json!({"login":"alice", "email":"b@example.org"})).is_err());
        let request = "protocol=https\nhost=gitee.com\nusername=alice\n";
        assert!(matches_request(&p, request));
        for invalid in [
            request.replace("https", "http"),
            request.replace("alice", "bob"),
            request.replace("gitee.com", "gitee.com.example.org"),
            format!("{request}host=gitee.com\n"),
            format!("{request}url=https://gitee.com/other\n"),
        ] {
            assert!(!matches_request(&p, &invalid));
        }
        let mut old = p.clone();
        old.gitee_oauth = false;
        assert_ne!(namespace(&p), namespace(&old));
        let mut bad = p;
        bad.host = "other.example.org".into();
        assert!(bad.validate().is_err());
    }

    #[test]
    fn interrupted_rotation_must_verify_before_releasing_the_saved_token() {
        let fresh = Tokens {
            access_token: "next-access".into(),
            refresh_token: "next-refresh".into(),
            created_at: 1234,
            expires_in: 3600,
            pending_verification: false,
        };
        let mut saved = String::new();
        let result = fresh.checked_access(
            true,
            |_| Err(failure()),
            |t| {
                saved = t.packed()?.to_string();
                Ok(())
            },
        );
        assert!(result.is_err());
        let waiting: Tokens = serde_json::from_str(&saved).unwrap();
        assert!(waiting.pending_verification);
        assert_eq!(waiting.refresh_token, "next-refresh");
        assert!(!waiting.expired(1235, None));
        assert!(waiting
            .checked_access(false, |_| Err(failure()), |_| panic!("unverified"))
            .is_err());
        let retry: Tokens = serde_json::from_str(&saved).unwrap();
        let access = retry
            .checked_access(
                false,
                |_| Ok(()),
                |t| {
                    saved = t.packed()?.to_string();
                    Ok(())
                },
            )
            .unwrap();
        assert_eq!(&*access, "next-access");
        let verified: Tokens = serde_json::from_str(&saved).unwrap();
        assert!(!verified.pending_verification);
        assert!(verified
            .checked_access(
                false,
                |_| panic!("already verified"),
                |_| panic!("unchanged")
            )
            .is_ok());
    }

    #[test]
    fn refresh_near_expiry_and_only_once_for_rejected_access_token() {
        let tokens = Tokens {
            access_token: "fresh".into(),
            refresh_token: "refresh".into(),
            created_at: 100,
            expires_in: 3600,
            pending_verification: false,
        };
        assert!(!tokens.expired(110, None));
        assert!(tokens.expired(3610, None));
        assert!(tokens.expired(110, Some("fresh")));
        assert!(!tokens.expired(110, Some("previous")));
        assert!(tokens.expired(50, None));
        let mut back: Tokens = serde_json::from_str(&tokens.packed().unwrap()).unwrap();
        assert!(back.valid());
        back.access_token.push('\n');
        assert!(!back.valid());
    }
}
