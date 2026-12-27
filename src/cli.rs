mod form;
mod help;

use self::form::Form;
use crate::{
    ask, auth, catalog, consent,
    git::{clone_repo, Repo},
    i18n::t,
    input::Back,
    menu,
    profile::{self, Accounts, Profile, MODES, PLATFORMS},
    projects, remote, settings, ui, yes, VERSION,
};
use anyhow::{anyhow, ensure, Result};
use std::{
    collections::BTreeMap,
    env,
    io::{self, IsTerminal},
};

pub(crate) fn platform(provider: &str) -> &'static str {
    PLATFORMS
        .iter()
        .find(|p| p.0 == provider && p.0 != "custom")
        .map_or(t("custom"), |p| p.1)
}

fn label(p: &Profile) -> &str {
    if p.host.is_empty() {
        t("global")
    } else {
        platform(&p.provider)
    }
}
fn account(p: &Profile) -> &str {
    if p.account.is_empty() {
        t("pending_account")
    } else {
        &p.account
    }
}
// 窄屏先折叠备注和提交名，始终保留登录账号。
const ACCOUNT_COLLAPSE: &[usize] = &[3, 1, 0];

fn account_rows(db: &Accounts) -> Vec<Vec<String>> {
    let mut rows = vec![["platform", "name", "account", "note"]
        .map(|k| t(k).to_string())
        .to_vec()];
    for p in &db.profiles {
        rows.push(vec![
            label(p).into(),
            if p.name.is_empty() {
                "—".into()
            } else {
                p.name.clone()
            },
            account(p).into(),
            if p.note.is_empty() {
                "—".into()
            } else {
                p.note.clone()
            },
        ]);
    }
    rows
}

fn print_numbered(mut rows: Vec<Vec<String>>) -> io::Result<()> {
    rows[0].insert(0, t("number").into());
    for (index, row) in rows[1..].iter_mut().enumerate() {
        row.insert(0, (index + 1).to_string());
    }
    ui::output(ui::table(rows).join("\n"))
}

fn details(p: &Profile, ordinal: usize, projects: &[projects::Project]) -> Vec<String> {
    let mut lines = vec![ui::section(&format!("{}  #{}", t("details"), ordinal))];
    let fields = [
        ("platform", label(p)),
        ("account", account(p)),
        ("commit_name", &p.name),
        ("email", &p.email),
        (
            "auth_method",
            if p.pending() {
                t("pending_account")
            } else {
                p.mode_label()
            },
        ),
        ("host", &p.host),
        ("note", if p.note.is_empty() { "—" } else { &p.note }),
    ];
    let mut fields = fields
        .into_iter()
        .map(|(k, v)| vec![t(k).to_string(), v.to_string()])
        .collect::<Vec<_>>();
    let helper = p.discovery.as_ref().map(|d| {
        if d.helper.is_empty() {
            "—"
        } else {
            d.helper.as_str()
        }
    });
    if let Some(value) = helper.filter(|_| ui::tty()) {
        fields.push(vec![t("helper").into(), value.into()]);
    }
    lines.extend(ui::fields(fields));
    if let Some(value) = helper.filter(|_| !ui::tty()) {
        lines.push(format!("{}  {value}", t("helper")));
    }
    if p.pending() {
        let tip = tr!("finish_import", ordinal);
        if ui::tty() {
            lines.extend(
                ui::wrap(&tip, ui::size().0.saturating_sub(4))
                    .into_iter()
                    .map(|line| format!("    {line}")),
            );
        } else {
            lines.push(tip);
        }
    }
    lines.push(String::new());
    lines.push(ui::section(&format!(
        "{}  ({})",
        t("projects"),
        projects.len()
    )));
    if !projects.is_empty() {
        let mut rows = vec![["repo_name", "location", "scope"]
            .map(|k| t(k).to_string())
            .to_vec()];
        for item in projects {
            let name = item
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            rows.push(vec![
                name,
                item.path.display().to_string(),
                t(item.scope).to_string(),
            ]);
        }
        lines.extend(ui::table(rows));
    }
    lines
}

fn browse(db: &mut Accounts) -> Result<()> {
    let mut index = 0;
    while !db.profiles.is_empty() {
        let rows = account_rows(db);
        let result = match menu::table(t("accounts"), &rows, index, true, ACCOUNT_COLLAPSE)? {
            menu::Action::Back => break,
            menu::Action::Open(i) => {
                index = i;
                let profile = &db.profiles[i];
                let projects = projects::for_profile(profile);
                menu::show_detail(|| details(profile, i + 1, &projects))?;
                continue;
            }
            menu::Action::Edit(i) => {
                index = i;
                save(db, Some(i + 1), &Options::new())
            }
            menu::Action::Delete(i) => {
                index = i;
                confirm_list_delete(db, i + 1)
            }
        };
        match result {
            Err(err) if err.is::<Back>() => {}
            result => result?,
        }
        index = index.min(db.profiles.len().saturating_sub(1));
        if db.profiles.is_empty() {
            ui::note(t("empty"));
        }
    }
    Ok(())
}
fn select(db: &Accounts, initial: usize) -> Result<usize> {
    ensure!(!db.profiles.is_empty(), "{}", t("empty"));
    let rows = account_rows(db);
    if !menu::interactive() {
        print_numbered(rows)?;
        return number(&ask(t("select_id"), None)?);
    }
    let menu::Action::Open(index) =
        menu::table(t("select_id"), &rows, initial, false, ACCOUNT_COLLAPSE)?
    else {
        return Err(anyhow!(Back));
    };
    let profile = &db.profiles[index];
    ui::note(format!(
        "#{}  {}  ·  {}",
        index + 1,
        label(profile),
        account(profile)
    ));
    Ok(index + 1)
}
fn repos(p: &Profile, ordinal: usize, items: Vec<catalog::Info>) -> Result<()> {
    ui::note(format!(
        "{ordinal}  {} @ {}  ·  {}",
        p.account,
        p.host,
        tr!("repo_count", items.len())
    ));
    if items.is_empty() {
        return Ok(());
    }
    let mut rows = vec![["relation", "visibility", "repo_name"]
        .map(|k| t(k).to_string())
        .to_vec()];
    for item in &items {
        let name = if item.owner == "personal"
            || (item.owner == "collaborator" && !profile::supports_existing(&p.provider))
        {
            item.name.rsplit('/').next().unwrap()
        } else {
            &item.name
        };
        rows.push(vec![
            t(item.owner).into(),
            t(item.visibility).into(),
            name.into(),
        ]);
    }
    if !menu::interactive() {
        print_numbered(rows)?;
        ui::output(tr!("clone_first", ordinal))?;
        return Ok(());
    }
    let title = format!("{}  ·  {} @ {}", t("repositories"), p.account, p.host);
    let mut initial = 0;
    loop {
        let menu::Action::Open(index) = menu::table(&title, &rows, initial, false, &[0, 1])? else {
            break;
        };
        initial = index;
        let item = &items[index];
        let url = catalog::lookup(p, ordinal, index + 1)?;
        ui::note(format!(
            "{}  ·  {}  ·  {}",
            item.name,
            t(item.owner),
            t(item.visibility)
        ));
        ui::note(&url);
        match yes(t("clone_now")) {
            Err(err) if err.is::<Back>() => continue,
            Ok(true) => match clone_repo(p, &url, None, false) {
                Err(err) if err.is::<Back>() => continue,
                result => result?,
            },
            Ok(false) => {}
            Err(err) => return Err(err),
        }
        break;
    }
    Ok(())
}
fn number(value: &str) -> Result<usize> {
    value
        .parse()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| anyhow!("{}", t("bad_id")))
}
fn pick<'a>(prompt: &str, options: &[(&'a str, &str)], default: &str) -> Result<&'a str> {
    if menu::interactive() {
        let titles = options.iter().map(|x| x.1.to_owned()).collect::<Vec<_>>();
        let initial = options.iter().position(|o| o.0 == default).unwrap_or(0);
        let n = menu::choose(prompt, &titles, initial)?;
        ensure!(n != 0, Back);
        return Ok(options[n - 1].0);
    }
    for (i, (_, label)) in options.iter().enumerate() {
        ui::output(format_args!("  {:>2}. {label}", i + 1))?;
    }
    let d = options
        .iter()
        .position(|item| item.0 == default)
        .unwrap_or(0)
        + 1;
    let index = number(&ask(prompt, Some(&d.to_string()))?)?;
    options
        .get(index - 1)
        .map(|x| x.0)
        .ok_or_else(|| anyhow!("{}", t("menu_number")))
}
type Options = BTreeMap<String, String>;

fn auth_choices(provider: &str, github_cloud: bool) -> Vec<(&'static str, &'static str)> {
    let mut modes = MODES.map(|(key, label)| (key, t(label))).to_vec();
    let existing = ("existing", t("existing"));
    if github_cloud {
        // 保留 SSH、令牌和浏览器授权原有的编号。
        modes[0] = existing;
    } else if profile::supports_existing(provider) {
        modes.push(existing);
    }
    modes
}

fn build(form: &mut Form<'_>, id: u64, old: Option<&Profile>) -> Result<Profile> {
    let opts = form.opts;
    let interactive = opts.is_empty();
    let mut provider = opts
        .get("--provider")
        .map(|s| s.to_lowercase())
        .or_else(|| old.map(|p| p.provider.clone()))
        .unwrap_or_default();
    if interactive {
        provider = form.pick(
            "platform",
            &PLATFORMS.map(|p| (p.0, platform(p.0))),
            &provider,
        )?;
    }
    ensure!(
        provider.is_empty() || PLATFORMS.iter().any(|p| p.0 == provider),
        "{}",
        t("bad_provider")
    );
    let official = PLATFORMS
        .iter()
        .find(|p| p.0 == provider)
        .map_or("github.com", |p| p.2);
    let mut custom = official.is_empty();
    if interactive && profile::dual_host(&provider) {
        let label = if provider == "forgejo" {
            "Codeberg"
        } else {
            t("cloud")
        };
        let hosted = format!("{label} ({official})");
        let custom_default = old.is_some_and(|p| {
            p.provider == provider && p.host != remote::normalize(official, &provider, &p.mode)
        });
        custom = form.pick(
            "hosting",
            &[("cloud", &hosted), ("self", t("self_hosted"))],
            if custom_default { "self" } else { "cloud" },
        )? == "self";
    }
    let prior = old.filter(|p| !p.host.is_empty() && p.provider == provider);
    let default = prior
        .filter(|p| {
            !interactive || custom && p.host != remote::normalize(official, &provider, &p.mode)
        })
        .map(|p| {
            if p.web_base.is_empty() {
                p.url()
            } else {
                p.web_base.clone()
            }
        });
    let provided = if interactive && custom {
        Some(form.field("--host", "host_prompt", default.as_deref())?)
    } else {
        opts.get("--host").cloned()
    };
    let address = provided
        .as_deref()
        .or(default.as_deref())
        .unwrap_or(official);
    let github_cloud = (provider == "github" || provider.is_empty())
        && remote::server(address, "token").is_ok_and(|(_, host)| host == "github.com");
    let preferred = if github_cloud { "token" } else { MODES[0].0 };
    let mut mode = opts
        .get("--mode")
        .cloned()
        .or_else(|| {
            old.map(|p| match p.mode.as_str() {
                "existing" if p.protocol == "ssh" => "ssh".into(),
                "existing"
                    if !profile::supports_existing(&provider)
                        && (interactive || opts.contains_key("--login")) =>
                {
                    preferred.into()
                }
                _ => p.mode.clone(),
            })
        })
        .unwrap_or_else(|| preferred.into());
    if interactive {
        let mut modes = auth_choices(&provider, github_cloud);
        if provider == "gitee"
            && remote::connection(address, "browser", custom)
                .is_ok_and(|(_, host, base)| profile::gitee_cloud(&provider, &host, &base))
        {
            if let Some((_, label)) = modes.iter_mut().find(|m| m.0 == "browser") {
                *label = t("gitee_oauth");
            }
        }
        mode = form.pick("auth_method", &modes, &mode)?;
    }
    let raw = if let Some(url) = provided {
        url
    } else if let Some(value) = default {
        value
    } else if official.is_empty() {
        form.field("--host", "host_prompt", None)?
    } else {
        official.to_string()
    };
    let raw = if let Some(domain) = raw.strip_prefix("ssh://").filter(|_| mode != "ssh") {
        domain.split(':').next().unwrap_or_default().to_string()
    } else {
        raw
    };
    let self_hosted = custom
        || (!interactive && opts.contains_key("--host"))
        || prior.is_some_and(|p| !p.web_base.is_empty());
    let (protocol, host, web_base) = remote::connection(&raw, &mode, self_hosted)?;
    if provider.is_empty() {
        let domain = host.split(':').next().unwrap();
        provider = if domain == "ssh.dev.azure.com" {
            "azure"
        } else {
            PLATFORMS
                .iter()
                .find(|p| p.2 == domain)
                .map_or("custom", |p| p.0)
        }
        .into();
    }
    let host = remote::normalize(&host, &provider, &mode);
    let same_login = old.is_some_and(|p| {
        p.mode == mode
            && p.host == host
            && p.provider == provider
            && p.protocol == protocol
            && p.web_base == web_base
            && opts.get("--account").is_none_or(|a| *a == p.account)
    });
    if mode == "password" && provider == "github" && host == "github.com" {
        ensure!(
            same_login
                && !interactive
                && !opts.contains_key("--login")
                && !opts.contains_key("--mode"),
            "{}",
            t("github_password")
        );
    }
    if mode == "existing" {
        ensure!(
            !opts.contains_key("--login")
                && (profile::supports_existing(&provider)
                    || (same_login && !opts.contains_key("--mode"))),
            "{}",
            t("bad_mode")
        );
    } else {
        ensure!(MODES.iter().any(|m| m.0 == mode), "{}", t("bad_mode"));
    }
    if matches!(mode.as_str(), "password" | "token")
        && (!same_login || opts.contains_key("--login"))
    {
        auth::require_manager()?;
    }
    let org = if provider == "azure" && mode == "browser" {
        form.field(
            "--org",
            "org",
            old.filter(|p| !p.org.is_empty()).map(|p| p.org.as_str()),
        )?
    } else {
        String::new()
    };
    let native = mode == "browser" && profile::gitee_cloud(&provider, &host, &web_base);
    let new_browser =
        old.is_none_or(|p| p.mode != "browser" || p.host != host || p.provider != provider);
    let reauthorize = interactive || opts.contains_key("--login");
    let authorize = if native {
        !same_login
            || reauthorize
            || (opts.contains_key("--mode") && old.is_some_and(|p| !p.gitee_oauth))
    } else {
        !opts.contains_key("--account") && (new_browser || reauthorize)
    };
    if mode == "browser" && authorize {
        let expected = if native {
            if let Some(account) = opts.get("--account") {
                profile::validate_account(account)?;
            }
            opts.get("--account")
                .cloned()
                .or_else(|| {
                    prior
                        .filter(|p| p.host == host && p.web_base.is_empty())
                        .map(|p| p.account.clone())
                })
                .unwrap_or_default()
        } else {
            String::new()
        };
        let mut p = Profile {
            legacy_auth: false,
            gitee_oauth: native,
            api_scopes: Default::default(),
            discovery: None,
            web_base,
            id,
            account: expected,
            name: String::new(),
            email: String::new(),
            note: String::new(),
            mode,
            host,
            protocol,
            provider,
            org,
            key: String::new(),
            ssh_user: "git".into(),
        };
        form.authorize(&mut p)?;
        let same = old.filter(|old| {
            old.host == p.host
                && (old.account == p.account
                    || (native && old.matches_login(&p.account, Some(&p.email))))
        });
        p.name = form.field(
            "--name",
            "commit_name",
            Some(same.map_or(&p.name, |o| &o.name)),
        )?;
        p.email = form.field(
            "--email",
            "email",
            same.map(|o| o.email.as_str())
                .or_else(|| (!p.email.is_empty()).then_some(&p.email)),
        )?;
        p.note = form.field("--note", "note_prompt", Some(old.map_or("", |p| &p.note)))?;
        if p.note == "-" {
            p.note.clear();
        }
        p.validate()?;
        return Ok(p);
    }
    let account = form.field(
        "--account",
        "account",
        old.map(|p| p.account.as_str()).filter(|s| !s.is_empty()),
    )?;
    let name = form.field(
        "--name",
        "commit_name",
        Some(
            old.filter(|p| !p.name.is_empty())
                .map_or(&account, |p| &p.name),
        ),
    )?;
    let email = form.field(
        "--email",
        "email",
        old.map(|p| p.email.as_str()).filter(|s| !s.is_empty()),
    )?;
    let mut note = form.field("--note", "note_prompt", Some(old.map_or("", |p| &p.note)))?;
    if note == "-" {
        note.clear();
    }
    let mut key = String::new();
    let mut ssh_user = "git".to_string();
    if mode == "ssh" {
        let file = form.field(
            "--key",
            "key_path",
            Some(
                old.filter(|p| !p.key.is_empty())
                    .map_or("~/.ssh/id_ed25519", |p| &p.key),
            ),
        )?;
        key = env::current_dir()?
            .join(profile::expand(&file))
            .to_string_lossy()
            .into_owned();
        let user = if matches!(provider.as_str(), "gitblit" | "sourceforge") {
            account.as_str()
        } else {
            "git"
        };
        ssh_user = form.field(
            "--ssh-user",
            "ssh_user",
            Some(
                old.filter(|p| p.mode == "ssh" && p.provider == provider && p.account == account)
                    .map_or(user, |p| p.ssh_user.as_str()),
            ),
        )?;
    }
    let p = Profile {
        legacy_auth: false,
        gitee_oauth: same_login && old.is_some_and(|p| p.gitee_oauth),
        api_scopes: Default::default(),
        discovery: None,
        web_base,
        id,
        name,
        email,
        account,
        note,
        mode,
        host,
        protocol,
        key,
        ssh_user,
        provider,
        org,
    };
    p.validate()?;
    Ok(p)
}
fn save(db: &mut Accounts, selected: Option<usize>, opts: &Options) -> Result<()> {
    let old = selected.map(|n| db.by_number(n).cloned()).transpose()?;
    let ordinal = selected.unwrap_or(db.profiles.len() + 1);
    let internal_id = old.as_ref().map_or(db.next_id, |p| p.id);
    if let Some(o) = old
        .as_ref()
        .filter(|o| o.pending() && opts.len() == 1 && opts.contains_key("--note"))
    {
        let note = &opts["--note"];
        db.change(|db| {
            let item = db.profiles.iter_mut().find(|p| p.id == o.id).unwrap();
            item.note = if note == "-" {
                String::new()
            } else {
                note.to_owned()
            };
            item.validate()
        })?;
        ui::success(format!("{} {ordinal}", t("saved")));
        return Ok(());
    }
    if opts.is_empty() {
        let title = t(if old.is_some() { "edit" } else { "add" });
        if menu::interactive() {
            println!("{}", ui::section(&format!("{title}  #{ordinal}")));
            ui::note(t("defaults"));
        } else {
            ui::output(format_args!("{title}  ·  {ordinal}  {}", t("defaults")))?;
        }
    }
    let (p, changed, grant) = Form::new(opts).collect(|form| {
        let mut p = build(form, internal_id, old.as_ref())?;
        if p.protocol == "http" {
            form.consent("http_warning")?;
        }
        let changed = old
            .as_ref()
            .is_none_or(|o| auth::namespace(o) != auth::namespace(&p));
        if changed && old.as_ref().is_some_and(Profile::has_credentials) {
            form.consent("remove_old")?;
        }
        let login = changed
            || p.mode == "ssh"
            || opts.contains_key("--login")
            || (opts.is_empty()
                && matches!(p.mode.as_str(), "password" | "token")
                && form.replace_secret(&p.mode)?);
        let grant = form.login(&p, login)?;
        p.legacy_auth =
            !login && !opts.contains_key("--mode") && old.as_ref().is_some_and(|o| o.legacy_auth);
        Ok((p, changed, grant))
    })?;
    let cleanup = old.as_ref().filter(|o| changed && o.has_credentials());
    persist_profile(db, &p, changed, grant)?;
    if old
        .as_ref()
        .is_some_and(|o| changed || o.key != p.key || o.ssh_user != p.ssh_user)
    {
        profile::remove(&p.cache())?;
    }
    if let Some(o) = cleanup {
        auth::erase(o).map_err(|_| anyhow!("{}", t("cleanup_failed")))?;
    }
    ui::success(format!(
        "{} {ordinal}  {} · {} @ {}",
        t("saved"),
        p.name,
        p.account,
        p.host
    ));
    ui::note(tr!("apply_hint", ordinal));
    Ok(())
}
fn persist_profile(
    db: &mut Accounts,
    p: &Profile,
    changed: bool,
    grant: Option<auth::Grant>,
) -> Result<()> {
    let mut new_grant = None;
    let result = db.change(|db| {
        if let Some(entry) = db.profiles.iter_mut().find(|x| x.id == p.id) {
            let discovery = entry.discovery.take();
            let scopes = std::mem::take(&mut entry.api_scopes);
            *entry = p.clone();
            entry.discovery = discovery;
            if !changed {
                entry.api_scopes = scopes;
            }
        } else {
            db.profiles.push(p.clone());
            db.next_id = db
                .next_id
                .checked_add(1)
                .ok_or_else(|| anyhow!("{}", t("bad_id")))?;
        }
        // 档案版本和编号通过并发检查后，才能覆盖对应的原生授权。
        if let Some(grant) = grant {
            grant.store(p)?;
            if changed {
                new_grant = Some(grant);
            }
        }
        Ok(())
    });
    if let Err(err) = result {
        if let Some(grant) = new_grant {
            if grant.rollback_new(p).is_err() {
                ui::warning(t("helper_error"));
            }
        }
        return Err(err);
    }
    Ok(())
}

fn delete_prompt(p: &Profile, ordinal: usize) -> String {
    let scope = t(if p.has_credentials() {
        "managed_scope"
    } else {
        "external_scope"
    });
    let name = if p.account.is_empty() && !p.name.is_empty() {
        &p.name
    } else {
        account(p)
    };
    let host = if p.host.is_empty() {
        label(p).to_owned()
    } else {
        format!("{} ({})", label(p), p.host)
    };
    tr!("delete_confirm", ordinal, name, host, scope)
}

fn confirm_list_delete(db: &mut Accounts, ordinal: usize) -> Result<()> {
    ui::caution(delete_prompt(db.by_number(ordinal)?, ordinal));
    let reply = crate::line(&format!("{} [y/N]", t("continue")))?;
    if reply.eq_ignore_ascii_case("y") {
        delete(db, ordinal, true)?;
    }
    Ok(())
}

fn delete(db: &mut Accounts, ordinal: usize, skip: bool) -> Result<()> {
    consent(&delete_prompt(db.by_number(ordinal)?, ordinal), skip)?;
    db.change(|db| {
        let p = db.by_number(ordinal)?;
        auth::erase(p)?;
        profile::remove(&p.cache())?;
        db.profiles.remove(ordinal - 1);
        Ok(())
    })?;
    ui::success(tr!("deleted", ordinal));
    Ok(())
}

fn bad() -> anyhow::Error {
    anyhow!("{}", t("bad_args"))
}
fn parse(action: &str, args: Vec<String>) -> Result<(Vec<String>, Options)> {
    let mut opts = Options::new();
    let mut rest = vec![];
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--" {
            rest.extend(args);
            break;
        }
        if !arg.starts_with('-') {
            rest.push(arg);
            continue;
        }
        let (key, value) = arg
            .split_once('=')
            .map_or((arg.as_str(), None), |(k, v)| (k, Some(v)));
        let (allowed, flag) = match key {
            "--provider" | "--account" | "--name" | "--email" | "--note" | "--mode" | "--host"
            | "--key" | "--ssh-user" => (matches!(action, "add" | "update"), false),
            "--org" => (matches!(action, "add" | "update" | "repo-list"), false),
            "--login" => (action == "update", true),
            "--api-port" => (action == "repo-list", false),
            "--ask-token" | "--use-git-token" => (action == "repo-list", true),
            "--remote" => (action == "use", false),
            "-y" | "--yes" => (
                matches!(action, "use" | "clone" | "repo-clone" | "reset" | "del"),
                true,
            ),
            _ => return Err(bad()),
        };
        if !allowed || (flag && value.is_some()) {
            return Err(bad());
        }
        let v = if flag {
            String::new()
        } else {
            value
                .map(String::from)
                .or_else(|| args.next())
                .ok_or_else(bad)?
        };
        opts.insert(key.to_string(), v);
    }
    Ok((rest, opts))
}
fn first(args: &[String]) -> &str {
    args.first().map_or("", String::as_str)
}
fn normalize(args: &mut Vec<String>) -> String {
    let head = first(args).to_string();
    if head.is_empty() {
        return String::new();
    }
    for (prefix, cmd) in [("-u", "update"), ("-d", "del")] {
        if let Some(id) = head
            .strip_prefix(prefix)
            .filter(|v| !v.is_empty() && v.bytes().all(|x| x.is_ascii_digit()))
        {
            args[0] = id.into();
            return cmd.into();
        }
    }
    if head.bytes().all(|x| x.is_ascii_digit()) {
        let next = |a: &[String]| a.get(1).map_or("", String::as_str).to_string();
        if matches!(next(args).as_str(), "repo" | "-r") {
            args.remove(1);
            match next(args).as_str() {
                "-c" | "clone" => {
                    args.remove(1);
                    return "repo-clone".into();
                }
                "-l" | "list" => {
                    args.remove(1);
                }
                _ => {}
            }
            return "repo-list".into();
        }
        if matches!(next(args).as_str(), "clone" | "-c") {
            args.remove(1);
            return "clone".into();
        }
        return "use".into();
    }
    args.remove(0);
    match head.as_str() {
        "-a" => "add",
        "-d" => "del",
        "-u" => "update",
        "-l" => "list",
        "-s" | "settings" => "setting",
        _ => &head,
    }
    .into()
}
pub fn run(mut args: Vec<String>) -> Result<()> {
    if first(&args) == "__gitee-credential" {
        return auth::gitee::credential(&args[1..]);
    }
    if matches!(first(&args), "-v" | "-V" | "--version") {
        ui::output(format_args!("git-switch {VERSION} (Rust)"))?;
        return Ok(());
    }
    if first(&args) == "help" {
        args.remove(0);
        args.push("--help".into());
    }
    if args.iter().any(|s| matches!(s.as_str(), "-h" | "--help")) {
        help::show(first(&args))?;
        return Ok(());
    }
    if args.len() == 1 && matches!(first(&args), "get" | "-g" | "--global") {
        let mut db = Accounts::load()?;
        crate::projects::import(&mut db)?;
        if !db.profiles.is_empty() {
            print_numbered(account_rows(&db))?;
        }
        return Ok(());
    }
    let global = matches!(first(&args), "-g" | "--global");
    if global {
        args.remove(0);
    }
    let action = normalize(&mut args);
    let action = action.as_str();
    ensure!(
        !global || matches!(action, "" | "use" | "current" | "reset"),
        "{}",
        t("bad_global")
    );
    if action == "setting" {
        return settings::run(&args);
    }
    let (rest, opts) = parse(action, args)?;
    let skip = opts.contains_key("-y") || opts.contains_key("--yes");
    let allowed = match action {
        "current" | "reset" | "add" | "" => 0..=0,
        "update" | "use" | "repo-list" => 1..=1,
        "del" | "list" => 0..=1,
        "clone" | "repo-clone" => 2..=3,
        _ => return Err(bad()),
    };
    if !allowed.contains(&rest.len()) {
        return Err(bad());
    }
    if action == "current" {
        return Repo::open(global)?.show();
    }
    if action == "reset" {
        return Repo::open(global)?.reset(skip);
    }
    let mut db = Accounts::load()?;
    if action == "list"
        || (action.is_empty() && (db.profiles.is_empty() || !io::stdin().is_terminal()))
    {
        if let Some(value) = rest.first() {
            let ordinal = number(value)?;
            let profile = db.by_number(ordinal)?;
            let projects = projects::for_profile(profile);
            if !ui::tty() {
                ui::output("")?;
            }
            ui::output(details(profile, ordinal, &projects).join("\n"))?;
        } else if db.profiles.is_empty() {
            ui::note(t("empty"));
        } else if menu::interactive() {
            return browse(&mut db);
        } else {
            print_numbered(account_rows(&db))?;
        }
        return Ok(());
    }
    if matches!(action, "add" | "update") {
        let selected = rest.first().map(|value| number(value)).transpose()?;
        loop {
            match save(&mut db, selected, &opts) {
                Err(err) if err.is::<Back>() && opts.is_empty() && menu::interactive() => continue,
                result => return result,
            }
        }
    }
    let mut initial = 0;
    loop {
        let ordinal = if rest.is_empty() {
            select(&db, initial)?
        } else {
            number(&rest[0])?
        };
        let result = if action == "del" {
            delete(&mut db, ordinal, skip)
        } else {
            operate(
                db.by_number(ordinal)?,
                ordinal,
                action,
                &rest,
                &opts,
                global,
                skip,
            )
        };
        match result {
            Err(err) if rest.is_empty() && err.is::<Back>() => initial = ordinal - 1,
            result => return result,
        }
    }
}

fn operate(
    p: &Profile,
    ordinal: usize,
    action: &str,
    rest: &[String],
    opts: &Options,
    global: bool,
    skip: bool,
) -> Result<()> {
    ensure!(!p.pending(), "{}", tr!("finish_import", ordinal));
    match action {
        "repo-list" => {
            let request = match (
                opts.contains_key("--ask-token"),
                opts.contains_key("--use-git-token"),
            ) {
                (true, true) => return Err(bad()),
                (true, false) => auth::TokenRequest::Ask,
                (false, true) => auth::TokenRequest::UseGit,
                _ => auth::TokenRequest::Default,
            };
            let port = opts
                .get("--api-port")
                .map(|v| {
                    v.parse::<u16>()
                        .map_err(|_| anyhow!("{}", t("port_option")))
                })
                .transpose()?;
            let items = Form::new(opts).collect(|form| {
                let mut org = opts.get("--org").unwrap_or(&p.org).to_owned();
                if p.provider == "azure" && org.is_empty() {
                    org = form.field("--org", "org", None)?;
                }
                if p.protocol == "http" || p.web_base.starts_with("http://") {
                    form.consent("http_warning")?;
                }
                catalog::refresh(p, &org, port, request)
            })?;
            return repos(p, ordinal, items);
        }
        "clone" | "repo-clone" => {
            let url = if action == "repo-clone" {
                catalog::lookup(p, ordinal, number(&rest[1])?)?
            } else {
                rest[1].clone()
            };
            clone_repo(p, &url, rest.get(2).map(String::as_str), skip)?;
        }
        _ => Repo::open(global)?.bind(p, opts.get("--remote").map(String::as_str), skip)?,
    }
    if global {
        ui::success(t("global_done"));
    }
    ui::success(format!(
        "{} {}  {} <{}>  ·  {} @ {}  ·  {}",
        t("bound"),
        ordinal,
        p.name,
        p.email,
        p.account,
        p.host,
        p.mode_label()
    ));
    if ["AUTHOR", "COMMITTER"].iter().any(|r| {
        ["NAME", "EMAIL"]
            .iter()
            .any(|k| env::var_os(format!("GIT_{r}_{k}")).is_some())
    }) {
        ui::caution(t("env_identity"));
    }
    Ok(())
}
