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
        ("gits list / -l", "list"),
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
fn table(rows: Vec<Vec<String>>) {
    let widths: Vec<_> = (0..rows[0].len())
        .map(|i| rows.iter().map(|row| row[i].width()).max().unwrap())
        .collect();
    for row in rows {
        let mut line = String::new();
        for (value, width) in row.iter().zip(&widths) {
            line.push_str(value);
            line.push_str(&" ".repeat(width - value.width() + 2));
        }
        println!("{}", line.trim_end());
    }
}
fn platform(provider: &str) -> &'static str {
    PLATFORMS
        .iter()
        .find(|p| p.0 == provider && p.0 != "custom")
        .map_or(t("custom"), |p| p.1)
}
fn list(db: &Accounts) {
    if db.profiles.is_empty() {
        println!("{}", t("empty"));
        return;
    }
    let mut rows = vec![["number", "platform", "name", "account", "note"]
        .map(|key| t(key).to_string())
        .to_vec()];
    for p in &db.profiles {
        rows.push(vec![
            p.id.to_string(),
            platform(&p.provider).into(),
            p.name.clone(),
            p.account.clone(),
            if p.note.is_empty() {
                "—".into()
            } else {
                p.note.clone()
            },
        ]);
    }
    table(rows)
}
fn select(db: &Accounts) -> Result<u64> {
    if menu::interactive() && !db.profiles.is_empty() {
        println!("{}", t("select_id"));
        let ids: Vec<_> = db.profiles.iter().map(|p| p.id).collect();
        let titles: Vec<_> = db
            .profiles
            .iter()
            .map(|p| {
                format!(
                    "{}  {}  {}  {}",
                    platform(&p.provider),
                    p.name,
                    p.account,
                    p.note
                )
            })
            .collect();
        let index = menu::numbered(&titles, &ids, 0)?;
        ensure!(index != 0, "{}", t("cancelled"));
        return Ok(ids[index - 1]);
    }
    list(db);
    ensure!(!db.profiles.is_empty(), "{}", t("empty"));
    number(&ask(t("select_id"), None)?)
}
fn repos(p: &Profile, items: Vec<catalog::Info>) {
    println!(
        "{}  {} @ {}  ·  {}",
        p.id,
        p.account,
        p.host,
        tr!("repo_count", items.len())
    );
    if items.is_empty() {
        return;
    }
    let mut rows = vec![["number", "relation", "visibility", "repo_name"]
        .map(|k| t(k).into())
        .to_vec()];
    for (i, item) in items.into_iter().enumerate() {
        let name = if matches!(item.owner, "personal" | "collaborator") {
            item.name.rsplit('/').next().unwrap()
        } else {
            &item.name
        };
        rows.push(vec![
            (i + 1).to_string(),
            t(item.owner).into(),
            t(item.visibility).into(),
            name.into(),
        ]);
    }
    table(rows);
    println!("{}", tr!("clone_first", p.id));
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
    if interactive
        && matches!(
            provider.as_str(),
            "github" | "gitee" | "gitea" | "gitlab" | "bitbucket" | "azure" | "forgejo"
        )
    {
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
    let modes: Vec<_> = MODES
        .iter()
        .filter(|m| m.0 != "browser" || profile::browser(&provider))
        .map(|m| (m.0, t(m.1)))
        .collect();
    let mut mode = opts
        .get("--mode")
        .cloned()
        .or_else(|| {
            old.filter(|p| modes.iter().any(|m| m.0 == p.mode))
                .map(|p| p.mode.clone())
        })
        .unwrap_or_else(|| "token".into());
    if interactive {
        mode = pick("auth_method", &modes, &mode)?.into();
    }
    let prior = old.filter(|p| p.provider == provider);
    let mut server = if custom {
        String::new()
    } else {
        official.to_string()
    };
    if let Some(p) = prior.filter(|p| {
        !interactive || (custom && p.host != remote::normalize(official, &provider, &p.mode))
    }) {
        server = if (p.mode == "ssh") == (mode == "ssh") {
            p.url()
        } else {
            p.host.split(':').next().unwrap().into()
        };
    }
    let raw = if interactive && !custom {
        official.into()
    } else {
        field(
            "--host",
            "host_prompt",
            (!server.is_empty()).then_some(&server),
        )?
    };
    let (protocol, host) = remote::server(&raw, &mode)?;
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
            *entry = p.clone();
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
        "current" | "reset" | "add" | "list" | "" => 0..=0,
        "update" | "use" | "repo-list" => 1..=1,
        "del" => 0..=1,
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
        list(&db);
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
    match action {
        "repo-list" => {
            let mut org = opts.get("--org").unwrap_or(&p.org).to_owned();
            if p.provider == "azure" && org.is_empty() {
                org = ask(t("org"), None)?;
            }
            if p.protocol == "http" {
                consent(t("http_warning"), false)?;
            }
            let port = opts
                .get("--api-port")
                .map(|v| {
                    v.parse::<u16>()
                        .map_err(|_| anyhow!("{}", t("port_option")))
                })
                .transpose()?;
            repos(
                p,
                catalog::refresh(p, &org, port, opts.contains_key("--ask-token"))?,
            );
            return Ok(());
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
