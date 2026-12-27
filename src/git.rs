use crate::{
    auth, consent,
    i18n::t,
    profile::{self, home, Profile},
    remote, ui,
};
use anyhow::{anyhow, ensure, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

pub type Config = BTreeMap<String, Vec<String>>;
const STATE: &str = "git-switch.state";

fn run(args: &[&str], optional: bool) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|_| anyhow!("{}", t("need_git")))?;
    if optional && output.status.code() == Some(1) {
        return Ok(String::new());
    }
    ensure!(output.status.success(), "{}", t("git_error"));
    Ok(String::from_utf8(output.stdout)?
        .trim_end_matches(['\r', '\n'])
        .to_string())
}
fn git(args: &[&str]) -> Result<String> {
    run(args, false)
}

fn load_config(path: &Path) -> Result<Config> {
    let mut map = Config::new();
    for item in git(&[
        "config",
        "--file",
        &path.to_string_lossy(),
        "--no-includes",
        "-z",
        "--list",
    ])?
    .split_terminator('\0')
    {
        let (key, val) = item.split_once('\n').unwrap_or((item, ""));
        map.entry(key.into()).or_default().push(val.into());
    }
    Ok(map)
}
fn valid_remote(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || "_./-".contains(c))
}
fn managed(key: &str) -> bool {
    if key == "core.sshcommand" {
        return true;
    }
    let Some((prefix, field)) = key.rsplit_once('.') else {
        return false;
    };
    if let Some(remote) = prefix.strip_prefix("remote.") {
        return valid_remote(remote) && matches!(field, "url" | "pushurl");
    }
    if let Some(endpoint) = prefix.strip_prefix("credential.") {
        return endpoint.contains("://")
            && remote::endpoint(endpoint, "existing").is_ok()
            && matches!(field, "username" | "helper" | "usehttppath");
    }
    matches!(prefix, "user" | "author" | "committer") && matches!(field, "name" | "email")
}

#[derive(Serialize, Deserialize)]
struct Binding {
    id: String,
    account: String,
    host: String,
    mode: String,
    remote: String,
    before: Config,
    after: Config,
}
impl Binding {
    fn parse(json: &str) -> Result<Self> {
        let s: Self = serde_json::from_str(json).map_err(|_| anyhow!("{}", t("bad_binding")))?;
        ensure!(
            s.before.keys().eq(s.after.keys())
                && s.before.keys().all(|k| managed(k))
                && [&s.id, &s.account, &s.host, &s.mode, &s.remote]
                    .iter()
                    .all(|v| !v.contains(char::is_control))
                && s.before
                    .values()
                    .chain(s.after.values())
                    .flatten()
                    .all(|v| !v.contains('\0')),
            "{}",
            t("bad_binding")
        );
        Ok(s)
    }
    fn matches(&self, current: &Config) -> bool {
        self.after
            .iter()
            .all(|(key, val)| values(current, key) == val)
    }
}
fn values<'a>(config: &'a Config, key: &str) -> &'a [String] {
    config.get(key).map_or(&[], Vec::as_slice)
}

fn helper_values(key: &str, global: bool, from_home: bool) -> Result<Vec<String>> {
    let mut cmd = Command::new("git");
    if from_home {
        cmd.current_dir(home())
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_COMMON_DIR");
    }
    cmd.arg("config");
    if global {
        cmd.args(["--global", "--includes"]);
    }
    let out = cmd.args(["--null", "--get-all", key]).output()?;
    ensure!(
        out.status.success() || out.status.code() == Some(1),
        "{}",
        t("git_error")
    );
    Ok(String::from_utf8(out.stdout)?
        .split_terminator('\0')
        .map(str::to_owned)
        .collect())
}

// 只把可识别的助手写回仓库，不能把任意 shell 脚本或其参数复制到 Git 配置。
fn portable_helper(value: &str, extended: bool) -> bool {
    if matches!(
        value,
        "" | "osxkeychain"
            | "libsecret"
            | "manager"
            | "manager-core"
            | "wincred"
            | "store"
            | "cache"
            | "oauth"
    ) {
        return true;
    }
    if !extended {
        return false;
    }
    let gh = value
        .strip_prefix('!')
        .and_then(|v| v.strip_suffix(" auth git-credential"));
    let executable = gh.unwrap_or(value);
    if !executable
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || b"/._-:+".contains(&c))
    {
        return false;
    }
    let path = Path::new(executable);
    if gh.is_some() {
        return executable == "gh"
            || (path.is_absolute() && path.file_stem().is_some_and(|s| s == "gh"));
    }
    path.is_absolute()
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("git-credential-"))
}

// 全局绑定保留了切换前的助手。仓库和 API 都用同一份还原逻辑，避免跨账号回退。
pub fn existing_helpers(p: &Profile, base: Option<&Config>) -> Result<Option<Vec<String>>> {
    let key = format!("credential.{}.helper", p.url());
    let from_home = base.is_none();
    let mut scoped = helper_values(&key, true, from_home)?;
    let managed = scoped
        .iter()
        .any(|v| v.contains("GCM_NAMESPACE=git-switch-"));
    let local = base.map_or(&[][..], |cfg| values(cfg, &key));
    if !managed && (from_home || !local.is_empty()) {
        return Ok(None);
    }
    if managed {
        let state = run(&["config", "--global", "--get", STATE], true)?;
        ensure!(!state.is_empty(), "{}", t("wrong_account"));
        let binding = Binding::parse(&state)?;
        ensure!(
            values(&binding.after, &key) == scoped,
            "{}",
            t("config_changed")
        );
        scoped = values(&binding.before, &key).to_vec();
    }
    let mut helpers = vec![String::new()];
    for item in helper_values("credential.helper", false, from_home)?
        .into_iter()
        .chain(scoped)
        .chain(local.iter().cloned())
    {
        if item.is_empty() {
            helpers.truncate(1);
        } else {
            helpers.push(item);
        }
    }
    let extended = profile::supports_existing(&p.provider);
    if helpers.iter().all(|h| portable_helper(h, extended)) {
        return Ok(Some(helpers));
    }
    ensure!(!managed || !extended, "{}", t("helper_error"));
    Ok(None)
}

fn project_auth(p: &Profile, base: &Config) -> Result<Config> {
    let mut result = auth::config(p)?;
    if p.mode != "existing" {
        return Ok(result);
    }
    if let Some(helpers) = existing_helpers(p, Some(base))? {
        let key = format!("credential.{}.helper", p.url());
        result.insert(key, helpers);
    }
    Ok(result)
}

fn config_path(global: bool) -> Result<PathBuf> {
    if global {
        if let Ok(path) = env::var("GIT_CONFIG_GLOBAL") {
            if !path.is_empty() {
                return Ok(profile::expand(&path));
            }
        }
        let home_file = home().join(".gitconfig");
        let xdg = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home().join(".config"))
            .join("git/config");
        return Ok(if xdg.is_file() && !home_file.exists() {
            xdg
        } else {
            home_file
        });
    }
    let root =
        git(&["rev-parse", "--git-common-dir"]).map_err(|_| anyhow!("{}", t("need_repo")))?;
    let path = Path::new(&root).join("config");
    ensure!(path.is_file(), "{}", t("config_file"));
    Ok(path)
}

pub struct Repo {
    global: bool,
    path: PathBuf,
    original: Option<Vec<u8>>,
    config: Config,
    state: Option<Binding>,
}
impl Repo {
    pub fn open(global: bool) -> Result<Self> {
        let path = config_path(global)?;
        ensure!(
            !path.is_symlink() && (!path.exists() || path.is_file()),
            "{}",
            t("config_file")
        );
        let original = profile::read(&path)?;
        let config = if original.is_some() {
            load_config(&path)?
        } else {
            Config::new()
        };
        let state = values(&config, STATE)
            .first()
            .map(|s| Binding::parse(s))
            .transpose()?;
        Ok(Self {
            global,
            path,
            original,
            config,
            state,
        })
    }
    fn effective(&self, key: &str) -> Result<String> {
        if self.global {
            run(&["config", "--global", "--get", key], true)
        } else {
            run(&["config", "--get", key], true)
        }
    }
    pub fn show(&self) -> Result<()> {
        ui::output(ui::section(t(if self.global { "global" } else { "local" })))?;
        if let Some(s) = &self.state {
            // 已删除的账号可能仍有本地绑定，不能将旧 ID 误显示为另一账号的新编号。
            let number =
                s.id.parse()
                    .ok()
                    .and_then(|id| profile::Accounts::load().ok()?.number_of(id))
                    .map_or_else(|| "—".to_owned(), |number| number.to_string());
            ui::note(format!(
                "{}  {}  {} @ {}  {}  {}",
                t("binding"),
                number,
                s.account,
                s.host,
                s.mode,
                s.remote
            ));
            if !s.matches(&self.config) {
                ui::caution(t("changed"));
            }
        } else {
            ui::note(t("not_bound"));
        }
        for (label, key) in [("commit_name", "user.name"), ("email", "user.email")] {
            let v = self.effective(key)?;
            ui::note(format!(
                "{}  {}",
                t(label),
                if v.is_empty() { t("unset") } else { &v }
            ));
        }
        Ok(())
    }
    fn baseline(&self) -> Result<Config> {
        let mut base = self.config.clone();
        if let Some(state) = &self.state {
            ensure!(state.matches(&base), "{}", t("config_changed"));
            base.extend(state.before.clone());
        }
        Ok(base)
    }
    fn apply(&self, changes: Config) -> Result<()> {
        profile::locked(&self.path, |tmp| {
            ensure!(
                profile::read(&self.path)? == self.original,
                "{}",
                t("config_changed")
            );
            fs::write(tmp, self.original.as_deref().unwrap_or_default())?;
            let path = tmp.to_string_lossy();
            for (key, items) in &changes {
                if values(&self.config, key) == items {
                    continue;
                }
                if items.is_empty() {
                    git(&["config", "--file", &path, "--unset-all", key])?;
                }
                for (i, value) in items.iter().enumerate() {
                    git(&[
                        "config",
                        "--file",
                        &path,
                        if i == 0 { "--replace-all" } else { "--add" },
                        key,
                        value,
                    ])?;
                }
            }
            let data = load_config(tmp)?;
            ensure!(
                changes.iter().all(|(k, v)| values(&data, k) == v),
                "{}",
                t("verification")
            );
            if self.original.is_some() {
                fs::set_permissions(tmp, fs::metadata(&self.path)?.permissions())?;
            }
            Ok(())
        })
    }
    pub fn reset(&self, skip: bool) -> Result<()> {
        let state = self
            .state
            .as_ref()
            .ok_or_else(|| anyhow!("{}", t("no_binding")))?;
        self.baseline()?;
        if state
            .before
            .iter()
            .any(|(k, v)| k.starts_with("remote.") && values(&self.config, k) != v)
        {
            consent(t("restore_url"), skip)?;
        }
        let mut changes = state.before.clone();
        changes.insert(STATE.into(), vec![]);
        self.apply(changes)?;
        if !self.global {
            crate::projects::remember();
        }
        ui::success(t(if self.global {
            "global_reset"
        } else {
            "local_reset"
        }));
        Ok(())
    }
    fn choose_remote(&self, requested: Option<&str>, warnings: &mut Vec<String>) -> Result<String> {
        if self.global {
            ensure!(requested.is_none(), "{}", t("no_remote_arg"));
            return Ok(String::new());
        }
        let output = git(&["remote"])?;
        let names: Vec<_> = output.lines().collect();
        let name = if let Some(name) = requested {
            name
        } else if names.is_empty() {
            warnings.push(t("no_remote").into());
            return Ok(String::new());
        } else if names.contains(&"origin") {
            "origin"
        } else {
            ensure!(names.len() == 1, "{}", t("many_remotes"));
            names[0]
        };
        ensure!(
            valid_remote(name) && names.contains(&name),
            "{}",
            t("unknown_remote")
        );
        if names.len() > 1 {
            ui::caution(tr!("shared_remote", name));
        }
        Ok(name.into())
    }
    fn urls(
        &self,
        p: &Profile,
        name: &str,
        base: &Config,
        warnings: &mut Vec<String>,
    ) -> Result<Config> {
        let mut urls = Config::new();
        for (kind, label) in [("url", "fetch"), ("pushurl", "push")] {
            let key = format!("remote.{name}.{kind}");
            let actual = values(&self.config, &key);
            let mut args = vec!["remote", "get-url"];
            if kind == "pushurl" {
                args.push("--push");
            }
            args.extend(["--all", name]);
            let effective = git(&args)?;
            let expected = if actual.is_empty() {
                values(&self.config, &format!("remote.{name}.url"))
            } else {
                actual
            };
            ensure!(
                expected.len() == 1 && effective == expected[0],
                "{}",
                t("complex_remote")
            );
            if actual.is_empty() {
                continue;
            }
            let original = values(base, &key);
            ensure!(original.len() == 1, "{}", t("complex_remote"));
            let target = remote::target(&original[0], p)?;
            if target != actual[0] {
                let old = remote::parse(&actual[0])?;
                warnings.push(format!(
                    "{name} {}  {}://{} → {target}",
                    t(label),
                    old.scheme,
                    old.host
                ));
            }
            urls.insert(key, vec![target]);
        }
        Ok(urls)
    }
    pub fn bind(&self, p: &Profile, requested: Option<&str>, skip: bool) -> Result<()> {
        let base = self.baseline()?;
        let mut warnings = vec![];
        let remote = self.choose_remote(requested, &mut warnings)?;
        let mut edits = Config::new();
        if let Some(old) = &self.state {
            if !old.remote.is_empty() && old.remote != remote {
                warnings.push(t("restore_previous").into());
            }
            edits = old.before.clone();
        }
        if p.protocol == "http" {
            warnings.push(t("http_warning").into());
        }
        if p.mode == "ssh" {
            ensure!(
                self.global || env::var_os("GIT_SSH_COMMAND").is_none(),
                "{}",
                t("env_ssh")
            );
            if !values(&base, "core.sshcommand").is_empty() {
                warnings.push(
                    t(if self.global {
                        "global_ssh"
                    } else {
                        "local_ssh"
                    })
                    .into(),
                );
            }
        }
        if !self.global
            && git(&["worktree", "list", "--porcelain"])?
                .lines()
                .filter(|l| l.starts_with("worktree "))
                .count()
                > 1
        {
            warnings.push(t("worktrees").into());
        }
        let mut after = if self.global {
            auth::config(p)?
        } else {
            project_auth(p, &base)?
        };
        if !remote.is_empty() {
            after.extend(self.urls(p, &remote, &base, &mut warnings)?);
        }
        for role in ["user", "author", "committer"] {
            for (field, value) in [("name", &p.name), ("email", &p.email)] {
                let key = format!("{role}.{field}");
                if role == "user"
                    || !values(&base, &key).is_empty()
                    || !self.effective(&key)?.is_empty()
                {
                    after.insert(key, vec![value.clone()]);
                }
            }
        }
        if !warnings.is_empty() {
            consent(&warnings.join("\n"), skip)?;
        }
        let before = after
            .keys()
            .map(|key| (key.clone(), values(&base, key).to_vec()))
            .collect();
        edits.extend(after.clone());
        let binding = Binding {
            id: p.id.to_string(),
            account: p.account.clone(),
            host: p.host.clone(),
            mode: p.mode.clone(),
            remote,
            before,
            after,
        };
        edits.insert(STATE.into(), vec![serde_json::to_string(&binding)?]);
        self.apply(edits)?;
        if !self.global {
            crate::projects::remember();
        }
        Ok(())
    }
}

pub fn clone_repo(p: &Profile, address: &str, dir: Option<&str>, skip: bool) -> Result<()> {
    let target = remote::target(address, p)?;
    if target != address {
        consent(&tr!("clone_url", target.as_str()), skip)?;
    }
    if p.protocol == "http" {
        consent(t("http_warning"), skip)?;
    }
    ensure!(
        p.mode != "ssh" || env::var_os("GIT_SSH_COMMAND").is_none(),
        "{}",
        t("env_ssh")
    );
    ensure!(
        git(&["ls-remote", "--get-url", "--", &target])? == target,
        "{}",
        t("rewrite")
    );
    let name = remote::parse(&target)?
        .path
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap();
    let name = dir.unwrap_or_else(|| name.strip_suffix(".git").unwrap_or(name));
    ensure!(!matches!(name, "" | "." | ".."), "{}", t("destination"));
    let dest = env::current_dir()?.join(profile::expand(name));
    let mut config = project_auth(p, &Config::new())?;
    config.insert("user.name".into(), vec![p.name.clone()]);
    config.insert("user.email".into(), vec![p.email.clone()]);
    let mut cmd = Command::new("git");
    for (key, items) in config {
        for value in items {
            cmd.arg("-c").arg(format!("{key}={value}"));
        }
    }
    ensure!(
        cmd.args(["clone", "--", &target])
            .arg(&dest)
            .status()?
            .success(),
        "{}",
        t("clone_error")
    );
    let previous = env::current_dir()?;
    env::set_current_dir(&dest)?;
    let result = Repo::open(false).and_then(|repo| repo.bind(p, Some("origin"), true));
    env::set_current_dir(previous)?;
    result.map_err(|e| anyhow!(tr!("bind_error", dest.display(), e)))?;
    ui::success(tr!("cloned", dest.display()));
    Ok(())
}

pub fn global_profile() -> Option<u64> {
    let repo = Repo::open(true).ok()?;
    let state = repo.state?;
    if !state.matches(&repo.config) {
        return None;
    }
    state.id.parse().ok()
}

pub fn project_config(path: &Path) -> Option<Config> {
    // 让 Git 解析普通仓库、子模块和链接工作树的 .git 文件。只查本地配置。
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["config", "--local", "--no-includes", "--null", "--list"])
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_COMMON_DIR")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let mut config = Config::new();
    for row in std::str::from_utf8(&output.stdout)
        .ok()?
        .split_terminator('\0')
    {
        let (key, value) = row.split_once('\n').unwrap_or((row, ""));
        if key == "remote.origin.url"
            && value
                .trim_end_matches('/')
                .trim_end_matches(".git")
                .to_lowercase()
                .ends_with("fischelchern/git-switch")
        {
            return None;
        }
        config.entry(key.to_owned()).or_default().push(value.into());
    }
    Some(config)
}
pub fn project_scope(path: &Path, p: &Profile, default: bool) -> Option<&'static str> {
    let config = project_config(path)?;
    if let Some(value) = values(&config, STATE).first() {
        let state = Binding::parse(value).ok()?;
        return (state.id == p.id.to_string()).then_some(if state.matches(&config) {
            "local"
        } else {
            "changed"
        });
    }
    if let Some(source) = &p.discovery {
        if source.projects.contains(path) {
            let matches = ["user.name", "user.email"]
                .iter()
                .zip([&p.name, &p.email])
                .all(|(k, v)| values(&config, k).last().is_none_or(|field| field == v));
            if matches && (!source.global || global_profile().is_none()) {
                return Some(if source.global { "global" } else { "local" });
            }
        }
    }
    if !default {
        return None;
    }
    // 若手工指定了不同提交身份，不将其误报为继承全局账号。
    for (key, expected) in [
        ("user.name", &p.name),
        ("user.email", &p.email),
        ("author.name", &p.name),
        ("author.email", &p.email),
        ("committer.name", &p.name),
        ("committer.email", &p.email),
    ] {
        if values(&config, key).last().is_some_and(|v| v != expected) {
            return None;
        }
    }
    Some("global")
}

pub fn global_config() -> Result<Config> {
    Ok(Repo::open(true)?.config)
}
