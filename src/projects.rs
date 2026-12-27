//! 只缓存见过的路径。详情以仓库当前的 Git 配置为准，不批量写仓库。
use crate::{
    git,
    i18n::t,
    profile::{self, config_dir, home, Profile},
};
use anyhow::Result;
use std::{
    collections::BTreeSet,
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn index() -> PathBuf {
    config_dir().join("projects.json")
}
fn saved() -> Result<BTreeSet<PathBuf>> {
    match profile::read(&index())? {
        Some(data) => Ok(serde_json::from_slice(&data)?),
        None => Ok(BTreeSet::new()),
    }
}
fn root() -> Option<PathBuf> {
    let out = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let path = PathBuf::from(
        String::from_utf8(out.stdout)
            .ok()?
            .trim_end_matches(['\n', '\r']),
    );
    path.is_absolute().then_some(path)
}
fn excluded(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    name.eq_ignore_ascii_case("git") || name.eq_ignore_ascii_case("git-switch") || name == ".git"
}
fn record() -> Result<()> {
    let Some(path) = root().filter(|p| !excluded(p)) else {
        return Ok(());
    };
    profile::locked(&index(), |tmp| {
        let mut paths = saved()?;
        paths.retain(|dir| dir.join(".git").exists());
        paths.insert(path);
        fs::write(tmp, serde_json::to_vec(&paths)?)?;
        Ok(())
    })
}
pub fn remember() {
    if record().is_err() {
        crate::ui::warning(t("index_error"));
    }
}
pub fn clear() -> Result<()> {
    profile::remove(&index())
}

fn discover(start: PathBuf, dirs: &mut BTreeSet<PathBuf>) {
    let mut pending = vec![start];
    while let Some(dir) = pending.pop() {
        if excluded(&dir) || dir.is_symlink() {
            continue;
        }
        if dir.join(".git").exists() {
            dirs.insert(dir.clone());
        }
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|f| f.is_dir()) {
                continue;
            }
            let name = entry.file_name();
            if name.to_string_lossy().starts_with('.')
                || matches!(name.to_str(), Some("Library" | "AppData" | "Applications"))
            {
                continue;
            }
            if matches!(
                name.to_str(),
                Some(
                    ".git"
                        | "node_modules"
                        | ".venv"
                        | "target"
                        | ".gradle"
                        | ".cache"
                        | ".idea"
                        | "vendor"
                        | "__pycache__"
                )
            ) {
                continue;
            }
            pending.push(entry.path());
        }
    }
}

pub struct Project {
    pub path: PathBuf,
    pub scope: &'static str,
}
fn all_paths() -> BTreeSet<PathBuf> {
    let mut paths = saved().unwrap_or_default();
    if let Some(path) = root() {
        paths.insert(path);
    }
    discover(home().join("WorkSpace"), &mut paths);
    if let Some(roots) = env::var_os("GIT_SWITCH_SCAN_ROOTS") {
        for path in env::split_paths(&roots).filter(|p| p.is_absolute()) {
            discover(path, &mut paths);
        }
    }
    paths.retain(|path| {
        !excluded(path)
            && !path.is_symlink()
            && !path.to_string_lossy().contains(char::is_control)
            && path.join(".git").exists()
    });
    paths
}
pub fn for_profile(p: &Profile) -> Vec<Project> {
    let default = git::global_profile() == Some(p.id);
    let mut result = Vec::new();
    let mut paths = all_paths();
    if let Some(d) = &p.discovery {
        paths.extend(
            d.projects
                .iter()
                .filter(|p| !excluded(p) && p.join(".git").exists())
                .cloned(),
        );
    }
    for path in paths {
        if let Some(scope) = git::project_scope(&path, p, default) {
            result.push(Project { path, scope });
        }
    }
    result
}

fn field<'a>(config: &'a git::Config, key: &str) -> Option<&'a str> {
    config
        .get(key)?
        .last()
        .map(String::as_str)
        .filter(|s| !s.is_empty() && !s.contains(char::is_control))
}

use crate::profile::{Accounts, Discovery};
use std::collections::BTreeMap;

// 用 Git 自身的 URL 匹配规则区分全局助手和特定域名的助手。
// 仅查询 helper 和 username 两个配置字段，不执行配置中的助手。
fn setting(dir: &Path, option: &str, url: &str) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(dir)
        .arg("config")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE");
    if url.is_empty() {
        cmd.args(["--get", option]);
    } else {
        cmd.args(["--get-urlmatch", option, url]);
    }
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    if value.is_empty() || value.contains(char::is_control) {
        None
    } else {
        Some(value)
    }
}
fn helper(value: &str) -> String {
    match value {
        "" => "",
        "manager" | "manager-core" => "GCM",
        _ if Path::new(value).file_name().is_some_and(|name| {
            name == "git-credential-manager" || name == "git-credential-manager.exe"
        }) =>
        {
            "GCM"
        }
        "store" | "osxkeychain" | "cache" | "wincred" | "libsecret" | "oauth" => value,
        _ if value.contains("GCM_NAMESPACE=git-switch-") => "GCM (git-switch)",
        _ if value.contains("gh auth git-credential") => "GitHub CLI",
        _ => t("other_helper"),
    }
    .into()
}
fn gh_login() -> String {
    let output = Command::new("gh")
        .current_dir(home())
        .args([
            "auth",
            "status",
            "--json",
            "hosts",
            "--jq",
            r#".hosts["github.com"][] | select(.active == true) | .login"#,
        ])
        .output();
    output
        .ok()
        .filter(|v| v.status.success())
        .and_then(|v| String::from_utf8(v.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn login(value: &str) -> String {
    if value.len() > 128
        || value.contains(char::is_control)
        || value.contains(char::is_whitespace)
        || value.contains([':', '/', '\\', '?', '#'])
        || [
            "ghp_",
            "gho_",
            "ghs_",
            "ghu_",
            "ghr_",
            "github_pat_",
            "glpat-",
            "gitea_",
        ]
        .iter()
        .any(|prefix| value.starts_with(prefix))
        || matches!(value, "oauth2" | "x-access-token" | "x-token-auth")
    {
        return String::new();
    }
    value.into()
}
fn provider(host: &str) -> String {
    let domain = host.split(':').next().unwrap_or_default();
    if host.is_empty() {
        return "custom".into();
    }
    if domain == "ssh.dev.azure.com" {
        return "azure".into();
    }
    profile::PLATFORMS
        .iter()
        .find(|v| v.2 == domain)
        .map_or("custom", |v| v.0)
        .into()
}

struct Candidates {
    profiles: Vec<Profile>,
    rows: Vec<Vec<String>>,
    github: Option<String>,
}
impl Candidates {
    fn inspect(&mut self, global: &git::Config, path: Option<&Path>, local: &git::Config) {
        let value = |key| {
            field(local, key)
                .or_else(|| field(global, key))
                .unwrap_or_default()
                .to_string()
        };
        let name = value("user.name");
        let email = value("user.email");
        let dir = home();
        let base = path.unwrap_or(&dir);
        let mut servers = BTreeMap::new();
        for (key, urls) in local {
            if key.starts_with("remote.") && (key.ends_with(".url") || key.ends_with(".pushurl")) {
                for url in urls {
                    if let Ok(parsed) = crate::remote::parse(url) {
                        servers.insert((parsed.host, parsed.scheme.to_string()), ());
                    }
                }
            }
        }
        if servers.is_empty() {
            servers.insert((String::new(), "https".into()), ());
        }
        let bound = local.contains_key("git-switch.state")
            || (!local.contains_key("user.name")
                && !local.contains_key("user.email")
                && global.contains_key("git-switch.state"));
        for ((host, proto), _) in servers {
            let provider = provider(&host);
            let address = if host.is_empty() {
                String::new()
            } else {
                format!("{proto}://{host}/")
            };
            let mut user = String::new();
            let method = if proto == "ssh" {
                "SSH".to_string()
            } else {
                let label =
                    helper(&setting(base, "credential.helper", &address).unwrap_or_default());
                if !host.is_empty() {
                    user =
                        login(&setting(base, "credential.username", &address).unwrap_or_default());
                    if user.is_empty() && label == "GitHub CLI" && host == "github.com" {
                        user = login(self.github.get_or_insert_with(gh_login));
                    }
                }
                label
            };
            let label = if host.is_empty() {
                "—"
            } else if provider == "custom" {
                &host
            } else {
                crate::cli::platform(&provider)
            };
            self.rows.push(vec![
                path.map(|v| v.display().to_string())
                    .unwrap_or_else(|| t("global").into()),
                label.into(),
                name.clone(),
                email.clone(),
                if method.is_empty() {
                    "—".into()
                } else {
                    method.clone()
                },
            ]);
            if bound || (name.is_empty() && email.is_empty() && user.is_empty()) {
                continue;
            }
            let source = Discovery {
                projects: path.into_iter().map(Path::to_owned).collect(),
                global: path.is_none(),
                helper: method,
            };
            let p = Profile {
                id: 1,
                api_scopes: Default::default(),
                web_base: String::new(),
                name: name.clone(),
                email: email.clone(),
                account: user,
                note: String::new(),
                mode: "existing".into(),
                legacy_auth: false,
                gitee_oauth: false,
                host,
                protocol: proto,
                key: String::new(),
                ssh_user: "git".into(),
                provider,
                org: String::new(),
                discovery: Some(source),
            };
            if p.validate().is_ok() {
                self.profiles.push(p);
            }
        }
    }
}

fn same_identity(a: &Profile, b: &Profile) -> bool {
    a.host == b.host
        && a.protocol == b.protocol
        && a.email.eq_ignore_ascii_case(&b.email)
        && a.name == b.name
        && (a.account.eq_ignore_ascii_case(&b.account)
            || a.account.is_empty()
            || b.account.is_empty())
}
fn merge(db: &mut Accounts, mut p: Profile) -> Result<()> {
    if let Some(found) = db.profiles.iter_mut().find(|v| same_identity(v, &p)) {
        if found.account.is_empty() && found.pending() {
            found.account = p.account;
        }
        if let Some(previous) = &mut found.discovery {
            let new = p.discovery.unwrap();
            previous.projects.extend(new.projects);
            if previous.helper.is_empty() {
                previous.helper = new.helper
            }
        }
        return Ok(());
    }
    p.id = db.next_id;
    db.next_id = db
        .next_id
        .checked_add(1)
        .ok_or_else(|| anyhow::anyhow!("{}", t("bad_id")))?;
    db.profiles.push(p);
    Ok(())
}
pub fn import(db: &mut Accounts) -> Result<()> {
    let global = git::global_config()?;
    let mut data = Candidates {
        profiles: vec![],
        rows: vec![["location", "platform", "commit_name", "email", "helper"]
            .map(|key| t(key).to_string())
            .to_vec()],
        github: None,
    };
    data.inspect(&global, None, &global);
    let mut paths = all_paths();
    discover(home(), &mut paths);
    for path in paths {
        if let Some(config) = git::project_config(&path) {
            data.inspect(&global, Some(&path), &config);
        }
    }
    crate::ui::output(crate::ui::section(t("get")))?;
    crate::ui::output(crate::ui::table(data.rows).join("\n"))?;
    if !data.profiles.is_empty() {
        db.change(|db| {
            for p in &mut db.profiles {
                if let Some(d) = &mut p.discovery {
                    d.projects.clear();
                }
            }
            for p in data.profiles {
                merge(db, p)?;
            }
            Ok(())
        })?;
    }
    crate::ui::output("")?;
    crate::ui::note(t("imported"));
    Ok(())
}
