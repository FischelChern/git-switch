use crate::{
    ask, auth, catalog, consent,
    git::{clone_repo, Repo},
    i18n::{t, LANGUAGES},
    menu,
    profile::{self, Accounts, Profile, MODES, PLATFORMS},
    remote, settings, yes, VERSION,
};
use anyhow::{anyhow, ensure, Result};
use std::{
    collections::BTreeMap,
    env,
    io::{self, IsTerminal},
};
use unicode_width::UnicodeWidthStr;

fn help(action: &str) {
    println!("git-switch {VERSION} (Rust)  ·  gits  ·  -h / --help / help");
    for (cmd, label) in [
        ("gits", "select_id"),
        ("gits add / -a", "add"),
        ("gits list / -l [ID]", "list"),
        ("gits get / -g", "get"),
        ("gits 2 [--remote upstream]", "switch"),
        ("gits -g 3", "global"),
        ("gits 2 clone / -c <URL> [DIR]", "clone"),
        ("gits 4 repo list / -r / -r -l", "repo_list"),
        ("gits 4 repo clone 1 / -r -c 1", "clone_index"),
        ("gits 4 -r --ask-token", "api_once"),
        ("gits update 2 / -u 2", "edit"),
        ("gits del / -d [ID]", "delete"),
        ("gits [-g] current", "binding"),
        ("gits [-g] reset", "reset"),
        ("gits setting / -s", "settings"),
        ("gits -s language [CODE]", "language"),
        ("gits -s update", "update"),
        ("gits -s uninstall", "uninstall"),
        ("gits -v / --version", "version"),
    ] {
        println!("  {cmd:<33} {}", t(label));
    }
    println!("\n{}", t("help_note"));
    if matches!(action, "add" | "update" | "-a" | "-u") {
        println!("--name  --email  --account  --note  --host  --org  --login (update)\n--mode token|browser|ssh|existing  --key  --ssh-user\n--provider {}",PLATFORMS.map(|p|p.0).join("|"));
    }
    if matches!(action, "-s" | "setting" | "settings") {
        println!("CODE  {}", LANGUAGES.map(|l| l.0).join("  "));
    }
}
fn aligned(rows: Vec<Vec<String>>) -> Vec<String> {
    let mut lines = vec![];
    let widths: Vec<_> = (0..rows[0].len())
        .map(|i| rows.iter().map(|row| row[i].width()).max().unwrap())
        .collect();
    for row in rows {
        let mut line = String::new();
        for (value, width) in row.iter().zip(&widths) {
            line.push_str(value);
            line.push_str(&" ".repeat(width - value.width() + 2));
        }
        lines.push(line.trim_end().to_owned());
    }
    lines
}
pub(crate) fn table(rows: Vec<Vec<String>>) {
    for line in aligned(rows) {
        println!("{line}");
    }
}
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

fn show_numbered(mut rows: Vec<Vec<String>>, ids: &[u64]) -> Result<Option<usize>> {
    if !menu::interactive() {
        rows[0].insert(0, t("number").into());
        for (row, id) in rows[1..].iter_mut().zip(ids) {
            row.insert(0, id.to_string());
        }
        table(rows);
        return Ok(None);
    }
    let rows = aligned(rows);
    println!("  {}  {}", t("number"), rows[0]);
    let n = menu::numbered(&rows[1..], ids, 0)?;
    Ok(n.checked_sub(1))
}

fn details(p: &Profile) {
    println!("\n{}  #{}", t("details"), p.id);
    let mode = MODES.iter().find(|m| m.0 == p.mode).unwrap().1;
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
                t(mode)
            },
        ),
        ("host", &p.host),
        ("note", if p.note.is_empty() { "—" } else { &p.note }),
    ];
    table(
        fields
            .into_iter()
            .map(|(k, v)| vec![t(k).to_string(), v.to_string()])
            .collect(),
    );
    if let Some(d) = &p.discovery {
        println!(
            "{}  {}",
            t("helper"),
            if d.helper.is_empty() {
                "—"
            } else {
                &d.helper
            }
        );
    }
    if p.pending() {
        println!("{}", tr!("finish_import", p.id));
    }
    let projects = crate::projects::for_profile(p);
    println!("\n{}  ({})", t("projects"), projects.len());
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
        table(rows);
    }
}

fn accounts(db: &Accounts) -> Result<Option<u64>> {
    if db.profiles.is_empty() {
        println!("{}", t("empty"));
        return Ok(None);
    }
    let ids: Vec<_> = db.profiles.iter().map(|p| p.id).collect();
    Ok(show_numbered(account_rows(db), &ids)?.map(|index| ids[index]))
}
fn select(db: &Accounts) -> Result<u64> {
    ensure!(!db.profiles.is_empty(), "{}", t("empty"));
    if let Some(id) = accounts(db)? {
        return Ok(id);
    }
    ensure!(!menu::interactive(), "{}", t("cancelled"));
    number(&ask(t("select_id"), None)?)
}
fn repos(p: &Profile, items: Vec<catalog::Info>) -> Result<()> {
    println!(
        "{}  {} @ {}  ·  {}",
        p.id,
        p.account,
        p.host,
        tr!("repo_count", items.len())
    );
    if items.is_empty() {
        return Ok(());
    }
    let mut rows = vec![["relation", "visibility", "repo_name"]
        .map(|k| t(k).to_string())
        .to_vec()];
    for item in &items {
        let name = if matches!(item.owner, "personal" | "collaborator") {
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
    let ids: Vec<_> = (1..=items.len() as u64).collect();
    if let Some(index) = show_numbered(rows, &ids)? {
        let item = &items[index];
        let url = catalog::lookup(p, index + 1)?;
        println!(
            "\n{}  {}  {}  {}\n{}",
            t("repo_name"),
            item.name,
            t(item.owner),
            t(item.visibility),
            url
        );
        if yes(t("clone_now"))? {
            clone_repo(p, &url, None, false)?;
        }
    } else if !menu::interactive() {
        println!("{}", tr!("clone_first", p.id));
    }
    Ok(())
}
fn number(value: &str) -> Result<u64> {
    value
        .parse()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| anyhow!("{}", t("bad_id")))
}
fn pick<'a>(prompt: &str, options: &[(&'a str, &str)], default: &str) -> Result<&'a str> {
    if menu::interactive() {
        println!("{}", t(prompt));
        let titles = options.iter().map(|x| x.1.to_owned()).collect::<Vec<_>>();
        let initial = options.iter().position(|o| o.0 == default).unwrap_or(0);
        let n = menu::choose(&titles, initial)?;
        ensure!(n != 0, "{}", t("cancelled"));
        return Ok(options[n - 1].0);
    }
    for (i, (_, label)) in options.iter().enumerate() {
        println!("  {:>2}. {label}", i + 1);
    }
    let d = options
        .iter()
        .position(|item| item.0 == default)
        .unwrap_or(0)
        + 1;
    let index = number(&ask(t(prompt), Some(&d.to_string()))?)?;
    options
        .get((index - 1) as usize)
        .map(|x| x.0)
        .ok_or_else(|| anyhow!("{}", t("menu_number")))
}
type Options = BTreeMap<String, String>;
fn build(opts: &Options, id: u64, old: Option<&Profile>) -> Result<(Profile, Option<auth::Grant>)> {
    let interactive = opts.is_empty();
    if interactive {
        println!(
            "{}  ·  {id}  {}",
            t(if old.is_some() { "edit" } else { "add" }),
            t("defaults")
        );
    }
    let field = |key: &str, prompt: &str, default: Option<&str>| -> Result<String> {
        if let Some(v) = opts.get(key) {
            return Ok(v.to_string());
        }
        if !interactive {
            if let Some(d) = default {
                return Ok(d.into());
            }
        }
        ask(t(prompt), default)
    };
    let mut provider = opts
        .get("--provider")
        .map(|s| s.to_lowercase())
        .or_else(|| old.map(|p| p.provider.clone()))
        .unwrap_or_default();
    if interactive {
        provider = pick(
            "platform",
            &PLATFORMS.map(|p| (p.0, platform(p.0))),
            &provider,
        )?
        .into();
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
        custom = pick(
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
        Some(field("--host", "host_prompt", default.as_deref())?)
    } else {
        opts.get("--host").cloned()
    };
    let modes = MODES.map(|(key, label)| (key, t(label)));
    let mut mode = opts
        .get("--mode")
        .cloned()
        .or_else(|| {
            old.filter(|p| modes.iter().any(|m| m.0 == p.mode))
                .map(|p| {
                    if p.pending() && p.protocol == "ssh" {
                        "ssh".into()
                    } else {
                        p.mode.clone()
                    }
                })
        })
        .unwrap_or_else(|| "token".into());
    if interactive {
        mode = pick("auth_method", &modes, &mode)?.into();
    }
    let raw = if let Some(url) = provided {
        url
    } else if let Some(value) = default {
        value
    } else if official.is_empty() {
        field("--host", "host_prompt", None)?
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
    let org = if provider == "azure" && mode == "browser" {
        field(
            "--org",
            "org",
            old.filter(|p| !p.org.is_empty()).map(|p| p.org.as_str()),
        )?
    } else {
        String::new()
    };
    if mode == "browser"
        && !opts.contains_key("--account")
        && (old.is_none()
            || interactive
            || opts.contains_key("--login")
            || old.is_some_and(|p| p.mode != "browser" || p.host != host || p.provider != provider))
    {
        let mut p = Profile {
            discovery: None,
            web_base,
            id,
            account: String::new(),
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
        let grant = auth::authorize(&mut p)?;
        let same = old.filter(|old| old.account == p.account && old.host == p.host);
        p.name = field(
            "--name",
            "commit_name",
            Some(same.map_or(&p.name, |o| &o.name)),
        )?;
        p.email = field(
            "--email",
            "email",
            same.map(|o| o.email.as_str())
                .or_else(|| (!p.email.is_empty()).then_some(&p.email)),
        )?;
        p.note = field("--note", "note_prompt", Some(old.map_or("", |p| &p.note)))?;
        if p.note == "-" {
            p.note.clear();
        }
        p.validate()?;
        return Ok((p, Some(grant)));
    }
    let account = field("--account", "account", old.map(|p| p.account.as_str()))?;
    let name = field(
        "--name",
        "commit_name",
        Some(old.map_or(&account, |p| &p.name)),
    )?;
    let email = field("--email", "email", old.map(|p| p.email.as_str()))?;
    let mut note = field("--note", "note_prompt", Some(old.map_or("", |p| &p.note)))?;
    if note == "-" {
        note.clear();
    }
    let mut key = String::new();
    let mut ssh_user = "git".to_string();
    if mode == "ssh" {
        let file = field(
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
        ssh_user = field(
            "--ssh-user",
            "ssh_user",
            Some(
                old.filter(|p| p.mode == "ssh" && p.provider == provider && p.account == account)
                    .map_or(user, |p| p.ssh_user.as_str()),
            ),
        )?;
    }
    let p = Profile {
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
    Ok((p, None))
}
fn save(db: &mut Accounts, id: Option<u64>, opts: &Options) -> Result<()> {
    let old = id.map(|n| db.get(n).cloned()).transpose()?;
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
        println!("{} {}", t("saved"), o.id);
        return Ok(());
    }
    let (p, grant) = build(opts, id.unwrap_or(db.next_id), old.as_ref())?;
    if p.protocol == "http" {
        consent(t("http_warning"), false)?;
    }
    let changed = old
        .as_ref()
        .is_none_or(|o| auth::namespace(o) != auth::namespace(&p));
    let cleanup = old.as_ref().filter(|o| changed && o.managed());
    if cleanup.is_some() {
        consent(t("remove_old"), false)?;
    }
    let login = changed
        || p.mode == "ssh"
        || opts.contains_key("--login")
        || (opts.is_empty() && p.mode == "token" && yes(t("replace_token"))?);
    if let Some(grant) = grant {
        grant.store(&p)?;
    } else if login {
        auth::login(&p)?;
    }
    db.change(|db| {
        if let Some(entry) = db.profiles.iter_mut().find(|x| x.id == p.id) {
            let discovery = entry.discovery.take();
            *entry = p.clone();
            entry.discovery = discovery;
        } else {
            db.profiles.push(p.clone());
            db.next_id = db
                .next_id
                .checked_add(1)
                .ok_or_else(|| anyhow!("{}", t("bad_id")))?;
        }
        Ok(())
    })?;
    if old
        .as_ref()
        .is_some_and(|o| changed || o.key != p.key || o.ssh_user != p.ssh_user)
    {
        profile::remove(&p.cache())?;
    }
    if let Some(o) = cleanup {
        auth::erase(o).map_err(|_| anyhow!("{}", t("cleanup_failed")))?;
    }
    println!(
        "{} {}  {} · {} @ {}",
        t("saved"),
        p.id,
        p.name,
        p.account,
        p.host
    );
    println!("{}", tr!("apply_hint", p.id));
    Ok(())
}
fn delete(db: &mut Accounts, id: u64, skip: bool) -> Result<()> {
    let p = db.get(id)?;
    let scope = t(if p.managed() {
        "managed_scope"
    } else {
        "external_scope"
    });
    consent(&tr!("delete_confirm", p.id, p.account, p.host, scope), skip)?;
    db.change(|db| {
        let p = db.get(id)?;
        auth::erase(p)?;
        profile::remove(&p.cache())?;
        db.profiles.retain(|p| p.id != id);
        Ok(())
    })?;
    println!("{}", tr!("deleted", id));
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
            "--ask-token" => (action == "repo-list", true),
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
    if matches!(first(&args), "-v" | "-V" | "--version") {
        println!("git-switch {VERSION} (Rust)");
        return Ok(());
    }
    if first(&args) == "help" {
        args.remove(0);
        args.push("--help".into());
    }
    if args.iter().any(|s| matches!(s.as_str(), "-h" | "--help")) {
        help(first(&args));
        return Ok(());
    }
    if args.len() == 1 && matches!(first(&args), "get" | "-g" | "--global") {
        let mut db = Accounts::load()?;
        crate::projects::import(&mut db)?;
        if !db.profiles.is_empty() {
            let mut rows = account_rows(&db);
            rows[0].insert(0, t("number").into());
            for (row, p) in rows[1..].iter_mut().zip(&db.profiles) {
                row.insert(0, p.id.to_string());
            }
            table(rows);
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
        if let Some(id) = rest.first() {
            details(db.get(number(id)?)?);
        } else if let Some(id) = accounts(&db)? {
            details(db.get(id)?);
        }
        return Ok(());
    }
    if action == "add" {
        return save(&mut db, None, &opts);
    }
    let id = if rest.is_empty() {
        select(&db)?
    } else {
        number(&rest[0])?
    };
    if action == "del" {
        return delete(&mut db, id, skip);
    }
    if action == "update" {
        return save(&mut db, Some(id), &opts);
    }
    let p = db.get(id)?;
    ensure!(!p.pending(), "{}", tr!("finish_import", p.id));
    match action {
        "repo-list" => {
            let mut org = opts.get("--org").unwrap_or(&p.org).to_owned();
            if p.provider == "azure" && org.is_empty() {
                org = ask(t("org"), None)?;
            }
            if p.protocol == "http" || p.web_base.starts_with("http://") {
                consent(t("http_warning"), false)?;
            }
            let port = opts
                .get("--api-port")
                .map(|v| {
                    v.parse::<u16>()
                        .map_err(|_| anyhow!("{}", t("port_option")))
                })
                .transpose()?;
            return repos(
                p,
                catalog::refresh(p, &org, port, opts.contains_key("--ask-token"))?,
            );
        }
        "clone" | "repo-clone" => {
            let url = if action == "repo-clone" {
                catalog::lookup(p, number(&rest[1])? as usize)?
            } else {
                rest[1].clone()
            };
            clone_repo(p, &url, rest.get(2).map(String::as_str), skip)?;
        }
        _ => Repo::open(global)?.bind(p, opts.get("--remote").map(String::as_str), skip)?,
    }
    if global {
        println!("{}", t("global_done"));
    }
    let mode = MODES.iter().find(|m| m.0 == p.mode).unwrap().1;
    println!(
        "{} {}  {} <{}>  ·  {} @ {}  ·  {}",
        t("bound"),
        p.id,
        p.name,
        p.email,
        p.account,
        p.host,
        t(mode)
    );
    if ["AUTHOR", "COMMITTER"].iter().any(|r| {
        ["NAME", "EMAIL"]
            .iter()
            .any(|k| env::var_os(format!("GIT_{r}_{k}")).is_some())
    }) {
        println!("{}", t("env_identity"));
    }
    Ok(())
}
