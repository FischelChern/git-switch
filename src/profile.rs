use crate::i18n::t;
use anyhow::{anyhow, ensure, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    env,
    fs::{self, OpenOptions},
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub const PLATFORMS: [(&str, &str, &str); 11] = [
    ("github", "GitHub", "github.com"),
    ("gitee", "Gitee", "gitee.com"),
    ("gitea", "Gitea", "gitea.com"),
    ("gitlab", "GitLab", "gitlab.com"),
    ("bitbucket", "Bitbucket", "bitbucket.org"),
    ("gitblit", "Gitblit", ""),
    ("sourceforge", "SourceForge", "git.code.sf.net"),
    ("azure", "Azure DevOps", "dev.azure.com"),
    ("gitcode", "GitCode", "gitcode.com"),
    ("forgejo", "Forgejo", "codeberg.org"),
    ("custom", "", ""),
];
pub const MODES: [(&str, &str); 4] = [
    ("password", "password"),
    ("ssh", "ssh_key"),
    ("token", "token"),
    ("browser", "browser"),
];
pub fn supports_existing(provider: &str) -> bool {
    matches!(provider, "github" | "gitee" | "gitea")
}
pub fn gitee_cloud(provider: &str, host: &str, web_base: &str) -> bool {
    provider == "gitee" && host == "gitee.com" && web_base.is_empty()
}
pub fn dual_host(provider: &str) -> bool {
    matches!(
        provider,
        "github" | "gitee" | "gitea" | "gitlab" | "bitbucket" | "azure" | "forgejo"
    )
}
pub fn home() -> PathBuf {
    env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(env::home_dir)
        .expect("HOME")
}
pub fn config_dir() -> PathBuf {
    env::var_os(if cfg!(windows) {
        "APPDATA"
    } else {
        "XDG_CONFIG_HOME"
    })
    .filter(|v| !v.is_empty())
    .map(PathBuf::from)
    .unwrap_or_else(|| {
        home().join(if cfg!(windows) {
            "AppData/Roaming"
        } else {
            ".config"
        })
    })
    .join("git-switch")
}
pub fn expand(path: &str) -> PathBuf {
    if let Some(tail) = path.strip_prefix("~/") {
        home().join(tail)
    } else {
        PathBuf::from(path)
    }
}
pub fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}
pub fn read(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(data) => Ok(Some(data)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

// 与 Git 一样，独占同目录 .lock 文件，校验完成后再整体替换。
pub fn locked(path: &Path, edit: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let mut name = path.as_os_str().to_owned();
    name.push(".lock");
    let tmp = PathBuf::from(name);
    let mut dir = fs::DirBuilder::new();
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        dir.mode(0o700);
        options.mode(0o600);
    }
    dir.recursive(true).create(path.parent().unwrap())?;
    options
        .create_new(true)
        .write(true)
        .open(&tmp)
        .map_err(|err| {
            if err.kind() == ErrorKind::AlreadyExists {
                anyhow!(tr!("busy", tmp.display()))
            } else {
                err.into()
            }
        })?;
    let result = edit(&tmp).and_then(|_| Ok(fs::rename(&tmp, path)?));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Discovery {
    #[serde(default)]
    pub projects: BTreeSet<PathBuf>,
    pub helper: String,
    pub global: bool,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub account: String,
    pub note: String,
    pub mode: String,
    // 旧版“密码 / Token”档案无法推断凭证种类，只有用户明确确认后才能复用。
    #[serde(skip)]
    pub legacy_auth: bool,
    // 原生授权使用独立凭证槽，旧版通用 OAuth 档案继续交给 GCM。
    #[serde(skip)]
    pub gitee_oauth: bool,
    pub host: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub web_base: String,
    pub protocol: String,
    #[serde(default)]
    pub key: String,
    #[serde(default = "git_user")]
    pub ssh_user: String,
    #[serde(default = "custom")]
    pub provider: String,
    #[serde(default)]
    pub org: String,
    // 仅记录已保存令牌的 API 目标摘要，凭证本身由系统凭证库保管。
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub api_scopes: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discovery: Option<Discovery>,
}
fn git_user() -> String {
    "git".into()
}
fn custom() -> String {
    "custom".into()
}
pub fn identifier(v: &str) -> bool {
    !v.is_empty()
        && !v.starts_with('-')
        && !matches!(v, "." | "..")
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}
pub fn validate_name(value: &str) -> Result<()> {
    ensure!(
        !value.trim().is_empty() && !value.contains(['<', '>']),
        "{}",
        t("bad_name")
    );
    Ok(())
}

pub fn validate_email(value: &str) -> Result<()> {
    ensure!(
        value
            .split_once('@')
            .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && !b.contains('@'))
            && !value.contains(['<', '>'])
            && !value.contains(char::is_whitespace),
        "{}",
        t("bad_email")
    );
    Ok(())
}

pub fn validate_account(value: &str) -> Result<()> {
    ensure!(
        !value.is_empty()
            && !value.contains([':', '/', '\\', '?', '#'])
            && !value.contains(char::is_whitespace),
        "{}",
        t("bad_login")
    );
    Ok(())
}

pub fn check_key_file(path: &Path) -> Result<()> {
    ensure!(
        !path.to_string_lossy().to_lowercase().ends_with(".pub")
            && path.is_file()
            && fs::File::open(path).is_ok(),
        "{}",
        t("bad_key")
    );
    Ok(())
}

impl Profile {
    pub fn matches_login(&self, login: &str, email: Option<&str>) -> bool {
        login.eq_ignore_ascii_case(&self.account)
            || (self.account.contains('@')
                && email.is_some_and(|value| value.eq_ignore_ascii_case(&self.account)))
    }

    pub fn can_confirm_token(&self) -> bool {
        supports_existing(&self.provider)
            && (self.mode == "existing" || (self.mode == "password" && self.legacy_auth))
    }

    pub fn login_name(&self) -> &str {
        if self.mode == "browser" && self.provider == "gitlab" {
            "oauth2"
        } else {
            &self.account
        }
    }
    pub fn url(&self) -> String {
        format!("{}://{}", self.protocol, self.host)
    }
    pub fn generic_oauth(&self) -> bool {
        match self.provider.as_str() {
            "github" | "gitlab" => false,
            "bitbucket" => self.host != "bitbucket.org",
            "azure" => self.host != "dev.azure.com",
            _ => true,
        }
    }
    pub fn managed(&self) -> bool {
        matches!(self.mode.as_str(), "password" | "token" | "browser")
    }
    pub fn has_credentials(&self) -> bool {
        self.managed() || !self.api_scopes.is_empty()
    }
    pub fn mode_label(&self) -> &'static str {
        if self.gitee_oauth {
            return t("gitee_oauth");
        }
        t(MODES
            .iter()
            .find(|m| m.0 == self.mode)
            .map_or("existing", |m| m.1))
    }
    pub fn cache(&self) -> PathBuf {
        config_dir()
            .join("repositories")
            .join(format!("{}.json", self.id))
    }
    pub fn check_key(&self) -> Result<()> {
        check_key_file(Path::new(&self.key))
    }
    pub fn pending(&self) -> bool {
        self.discovery.is_some()
            && self.mode == "existing"
            && (self.name.is_empty()
                || self.email.is_empty()
                || self.account.is_empty()
                || self.host.is_empty()
                || self.protocol == "ssh")
    }
    pub fn validate_connection(&self) -> Result<()> {
        ensure!(self.id > 0, "{}", t("bad_id"));
        ensure!(
            !self.gitee_oauth
                || (gitee_cloud(&self.provider, &self.host, &self.web_base)
                    && self.mode == "browser"
                    && self.protocol == "https"
                    && self.org.is_empty()),
            "{}",
            t("bad_host")
        );
        for field in [
            &self.name,
            &self.email,
            &self.account,
            &self.note,
            &self.mode,
            &self.host,
            &self.web_base,
            &self.protocol,
            &self.key,
            &self.ssh_user,
            &self.provider,
            &self.org,
        ] {
            ensure!(
                field.len() <= 8192 && !field.chars().any(char::is_control),
                "{}",
                t("bad_field")
            );
        }
        // 仍允许读取其他平台导入的 existing 档案。
        ensure!(
            self.mode == "existing" || MODES.iter().any(|m| m.0 == self.mode),
            "{}",
            t("bad_mode")
        );
        ensure!(
            self.api_scopes
                .iter()
                .all(|scope| scope.len() == 24 && scope.bytes().all(|b| b.is_ascii_hexdigit())),
            "{}",
            t("bad_field")
        );
        ensure!(
            PLATFORMS.iter().any(|p| p.0 == self.provider),
            "{}",
            t("bad_provider")
        );
        if let Some(source) = &self.discovery {
            ensure!(
                !source.helper.contains(char::is_control)
                    && source.projects.iter().all(|path| path.is_absolute()
                        && !path.to_string_lossy().contains(char::is_control)),
                "{}",
                t("bad_field")
            );
        }
        if self.pending() && self.host.is_empty() {
            return Ok(());
        }
        let mode = if self.pending() && self.protocol == "ssh" {
            "ssh"
        } else {
            &self.mode
        };
        let (protocol, host) = crate::remote::endpoint(&self.url(), mode)?;
        ensure!(
            host == self.host && protocol == self.protocol,
            "{}",
            t("bad_host")
        );
        if !self.web_base.is_empty() {
            let url = url::Url::parse(&self.web_base).map_err(|_| anyhow!("{}", t("bad_host")))?;
            ensure!(
                matches!(url.scheme(), "http" | "https")
                    && url.username().is_empty()
                    && url.password().is_none()
                    && url.fragment().is_none()
                    && url.query().is_none()
                    && url.host_str() == self.host.split(':').next()
                    && (self.mode == "ssh" || self.web_base.starts_with(&(self.url() + "/"))),
                "{}",
                t("bad_host")
            );
        }
        if self.mode == "ssh" {
            ensure!(identifier(&self.ssh_user), "{}", t("bad_ssh_user"));
            ensure!(
                Path::new(&self.key).is_absolute() && !self.key.contains(['%', '$']),
                "{}",
                t("bad_key")
            );
        }
        if self.mode == "browser" && self.provider == "azure" {
            ensure!(identifier(&self.org), "{}", t("need_org"));
        }
        Ok(())
    }
    pub fn validate(&self) -> Result<()> {
        self.validate_connection()?;
        if self.pending() {
            return Ok(());
        }
        validate_name(&self.name)?;
        validate_email(&self.email)?;
        validate_account(&self.account)?;
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
pub struct Accounts {
    #[serde(default)]
    separate_auth: bool,
    // 1.1.2 严格检查 Profile 字段，把迁移标记放在可扩展的档案列表层。
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    legacy_auth_ids: BTreeSet<u64>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    gitee_oauth_ids: BTreeSet<u64>,
    pub next_id: u64,
    pub profiles: Vec<Profile>,
    #[serde(skip)]
    original: Option<Vec<u8>>,
}
impl Accounts {
    pub fn load() -> Result<Self> {
        let path = config_dir().join("accounts.json");
        let original = read(&path)?;
        let Some(bytes) = &original else {
            return Ok(Self {
                separate_auth: true,
                legacy_auth_ids: BTreeSet::new(),
                gitee_oauth_ids: BTreeSet::new(),
                next_id: 1,
                profiles: vec![],
                original: None,
            });
        };
        let invalid = || anyhow!(tr!("bad_profiles", path.display()));
        let mut db: Self = serde_json::from_slice(bytes).map_err(|_| invalid())?;
        db.profiles.sort_by_key(|p| p.id);
        let mut last = 0;
        for p in &mut db.profiles {
            p.gitee_oauth = db.gitee_oauth_ids.contains(&p.id);
            // 旧版把密码和令牌都写成 token。未经明确选择，不把它用作 API 令牌。
            if !db.separate_auth && p.mode == "token" {
                p.mode = "password".into();
                p.legacy_auth = supports_existing(&p.provider);
            } else if p.mode == "password" {
                p.legacy_auth = db.legacy_auth_ids.contains(&p.id);
            }
            if p.id <= last || p.validate().is_err() {
                return Err(invalid());
            }
            last = p.id;
        }
        if db.next_id <= last {
            return Err(invalid());
        }
        db.separate_auth = true;
        db.original = original;
        Ok(db)
    }
    // 用户输入的是当前列表的行号。持久化 ID 仅供 Git 绑定、凭证和缓存使用。
    pub fn by_number(&self, number: usize) -> Result<&Profile> {
        number
            .checked_sub(1)
            .and_then(|index| self.profiles.get(index))
            .ok_or_else(|| anyhow!("{}", t("unknown_id")))
    }
    pub fn number_of(&self, id: u64) -> Option<usize> {
        self.profiles.iter().position(|p| p.id == id).map(|i| i + 1)
    }
    pub fn change(&mut self, mutate: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        let path = config_dir().join("accounts.json");
        let mut written = Vec::new();
        locked(&path, |tmp| {
            ensure!(read(&path)? == self.original, "{}", t("profiles_changed"));
            mutate(self)?;
            self.legacy_auth_ids = self
                .profiles
                .iter()
                .filter(|p| p.legacy_auth && p.mode == "password")
                .map(|p| p.id)
                .collect();
            self.gitee_oauth_ids = self
                .profiles
                .iter()
                .filter(|p| p.gitee_oauth)
                .map(|p| p.id)
                .collect();
            written = serde_json::to_vec_pretty(self)?;
            fs::write(tmp, &written)?;
            Ok(())
        })?;
        // 列表中可以连续编辑。只有原子替换成功后，才更新下次并发检查的基准。
        self.original = Some(written);
        Ok(())
    }
}
