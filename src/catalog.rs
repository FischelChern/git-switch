use crate::{
    auth,
    i18n::t,
    profile::{self, Profile},
    remote, VERSION,
};
use anyhow::{anyhow, bail, ensure, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::{
    blocking::Client,
    header::{HeaderMap, HeaderValue, AUTHORIZATION},
    redirect::Policy,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashSet},
    fmt, fs,
    time::Duration,
};
use zeroize::Zeroizing;

pub struct Info {
    pub name: String,
    pub owner: &'static str,
    pub visibility: &'static str,
}
fn invalid() -> anyhow::Error {
    anyhow!("{}", t("api_error"))
}
fn string(v: &Value) -> Result<&str> {
    v.as_str()
        .filter(|s| !s.is_empty() && !s.contains(char::is_control))
        .ok_or_else(invalid)
}
fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(invalid)
}
fn visibility(row: &Value) -> &'static str {
    if let Some(v) = row["visibility"].as_str() {
        return match v.to_ascii_lowercase().as_str() {
            "private" => "private",
            "public" => "public",
            "internal" => "internal",
            _ => "unknown",
        };
    }
    if row["internal"] == true {
        return "internal";
    }
    match row["private"]
        .as_bool()
        .or_else(|| row["is_private"].as_bool())
    {
        Some(true) => "private",
        Some(false) => "public",
        None => "unknown",
    }
}
fn relation(account: &str, row: &Value, name: &str, owned: bool) -> &'static str {
    let ns = &row["namespace"];
    let owner = &row["owner"];
    let kind = [&ns["kind"], &ns["type"], &owner["type"]]
        .iter()
        .find_map(|v| v.as_str())
        .unwrap_or_default()
        .to_lowercase();
    if matches!(
        kind.as_str(),
        "organization" | "org" | "enterprise" | "group" | "team"
    ) || row["organization"].is_object()
        || row["organization"] == true
        || owner["is_organization"] == true
    {
        return "team";
    }
    let login = [&ns["path"], &owner["login"], &owner["username"]]
        .iter()
        .find_map(|v| v.as_str())
        .or_else(|| name.split_once('/').map(|v| v.0))
        .unwrap_or_default();
    if owned || login.eq_ignore_ascii_case(account) {
        return "personal";
    }
    if matches!(kind.as_str(), "user" | "individual")
        && !login.is_empty()
        && !account.contains('@')
        && !matches!(
            account.to_lowercase().as_str(),
            "oauth2" | "x-token-auth" | "x-access-token"
        )
    {
        return "collaborator";
    }
    "unknown"
}
fn api_host(p: &Profile) -> &str {
    let host = if p.mode == "ssh" {
        p.host.split(':').next().unwrap()
    } else {
        &p.host
    };
    match (p.provider.as_str(), host) {
        ("github", "github.com") => "api.github.com",
        ("gitcode", "gitcode.com") => "api.gitcode.com",
        ("sourceforge", "git.code.sf.net") => "sourceforge.net",
        ("bitbucket", "bitbucket.org") => "api.bitbucket.org",
        ("azure", "ssh.dev.azure.com") => "dev.azure.com",
        _ => host,
    }
}
fn authorization(p: &Profile, once: bool, secret: &str) -> Result<HeaderValue> {
    let basic = p.provider == "gitblit"
        || (matches!(p.provider.as_str(), "azure" | "bitbucket") && (p.mode != "browser" || once));
    let value = Zeroizing::new(if basic {
        let user =
            if p.provider == "bitbucket" && p.host == "bitbucket.org" && !p.account.contains('@') {
                &p.email
            } else {
                &p.account
            };
        let pair = Zeroizing::new(format!("{user}:{secret}"));
        let mut header = "Basic ".to_owned();
        STANDARD.encode_string(pair.as_bytes(), &mut header);
        header
    } else {
        ensure!(
            secret.bytes().all(|c| c.is_ascii_graphic()),
            "{}",
            t("bad_secret")
        );
        let scheme = if matches!(p.provider.as_str(), "gitea" | "forgejo")
            && (p.mode != "browser" || once)
        {
            "token"
        } else {
            "Bearer"
        };
        format!("{scheme} {secret}")
    });
    let mut header = HeaderValue::from_str(&value).map_err(|_| anyhow!("{}", t("bad_secret")))?;
    header.set_sensitive(true);
    Ok(header)
}

struct Api {
    origin: String,
    http: Client,
}

#[derive(Debug)]
enum AccessDenied {
    Http(u16),
    WrongAccount,
}

impl fmt::Display for AccessDenied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http(status) => write!(f, "{} (HTTP {status})", t("need_api")),
            Self::WrongAccount => f.write_str(t("api_wrong_account")),
        }
    }
}

impl Api {
    fn origin(p: &Profile, port: Option<u16>) -> Result<String> {
        let scheme = if p.protocol == "http" {
            "http"
        } else {
            "https"
        };
        let base = if !p.web_base.is_empty() {
            p.web_base.clone()
        } else {
            format!("{scheme}://{}", api_host(p))
        };
        let Some(port) = port else {
            return Ok(base);
        };
        ensure!(p.mode == "ssh" && port != 0, "{}", t("port_option"));
        let mut url = url::Url::parse(&base).map_err(|_| anyhow!("{}", t("bad_host")))?;
        url.set_port(Some(port))
            .map_err(|_| anyhow!("{}", t("port_option")))?;
        Ok(url.as_str().trim_end_matches('/').to_owned())
    }
    fn new(origin: String, authorization: HeaderValue) -> Result<Self> {
        let local = url::Url::parse(&origin)?
            .host_str()
            .is_some_and(|v| matches!(v, "127.0.0.1" | "localhost" | "[::1]"));
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, authorization);
        let builder = Client::builder();
        let http = if local { builder.no_proxy() } else { builder }
            .default_headers(headers)
            .redirect(Policy::none())
            .timeout(Duration::from_secs(30))
            .user_agent(format!("git-switch/{VERSION}"))
            .build()?;
        Ok(Self { origin, http })
    }
    fn get(&self, path: &str) -> Result<(Value, HeaderMap)> {
        ensure!(
            path.starts_with('/') && !path.starts_with("//"),
            "{}",
            t("api_error")
        );
        let resp = self
            .http
            .get(format!("{}{path}", self.origin))
            .header("Accept", "application/json")
            .send()
            .map_err(|_| anyhow!("{}", t("network_error")))?;
        let status = resp.status().as_u16();
        if status == 429
            || (status == 403
                && (resp.headers().contains_key("retry-after")
                    || resp
                        .headers()
                        .get("x-ratelimit-remaining")
                        .is_some_and(|v| v == "0")))
        {
            bail!("{} (HTTP {status})", t("api_rate_limit"));
        }
        if matches!(status, 401 | 403) {
            bail!(AccessDenied::Http(status));
        }
        ensure!(status == 200, "{} (HTTP {status})", t("api_error"));
        let headers = resp.headers().clone();
        Ok((resp.json().map_err(|_| invalid())?, headers))
    }
    fn verified_login(&self, p: &Profile) -> Result<String> {
        let path = match p.provider.as_str() {
            "github" if self.origin == "https://api.github.com" => "/user",
            "github" => "/api/v3/user",
            "gitee" => "/api/v5/user",
            "gitea" => "/api/v1/user",
            _ => return Ok(p.account.clone()),
        };
        let (user, _) = self.get(path)?;
        let login = string(&user["login"])?;
        ensure!(
            p.matches_login(login, user["email"].as_str()),
            AccessDenied::WrongAccount
        );
        Ok(login.to_owned())
    }
    fn pages(&self, path: &str, provider: &str) -> Result<Vec<Value>> {
        let size = if path.starts_with("/api/v1/") {
            "limit"
        } else {
            "per_page"
        };
        let separator = if path.contains('?') { '&' } else { '?' };
        let mut items = vec![];
        let mut seen = HashSet::new();
        for page in 1usize.. {
            let (data, h) = self.get(&format!("{path}{separator}page={page}&{size}=100"))?;
            let Value::Array(rows) = data else {
                return Err(invalid());
            };
            if rows.is_empty() {
                break;
            }
            // 有些服务器忽略 page，仓库的更新时间等字段却会变化。
            let ids = rows
                .iter()
                .map(|row| {
                    ["id", "full_name", "path_with_namespace"]
                        .iter()
                        .find_map(|k| row.get(*k).filter(|v| !v.is_null()))
                        .unwrap_or(row)
                        .to_string()
                })
                .collect::<Vec<_>>();
            ensure!(seen.insert(ids), "{}", t("page_error"));
            let count = rows.len();
            items.extend(rows);
            let more = if let Some(value) = h.get("X-Next-Page") {
                !value.is_empty() && value != "0"
            } else if let Some(n) = h.get("X-Total-Count").or_else(|| h.get("total_count")) {
                items.len() < n.to_str()?.parse::<usize>()?
            } else if let Some(n) = h.get("total_page") {
                page < n.to_str()?.parse::<usize>()?
            } else if let Some(link) = h.get("Link") {
                let link = link.to_str().unwrap_or_default();
                link.split(',').any(|part| {
                    part.split(';').skip(1).any(|attr| {
                        matches!(attr.trim(), "rel=\"next\"" | "rel='next'" | "rel=next")
                    })
                })
            } else {
                // Gitea 的实例可能把 limit 截断到 50 或更小。
                provider == "gitea" || count >= 100
            };
            if !more {
                break;
            }
        }
        Ok(items)
    }
    // 部分 Gitea 版本不返回 owner.type。组织权限可选，不能因此丢失已查到的仓库。
    fn classify_gitea(&self, entries: &mut BTreeMap<String, Info>) {
        if !entries.values().any(|info| info.owner == "unknown") {
            return;
        }
        let teams = self.pages("/api/v1/user/orgs", "gitea").ok().map(|orgs| {
            orgs.iter()
                .filter_map(|org| {
                    org["username"]
                        .as_str()
                        .or_else(|| org["name"].as_str())
                        .map(str::to_ascii_lowercase)
                })
                .collect::<HashSet<_>>()
        });
        for info in entries.values_mut().filter(|info| info.owner == "unknown") {
            info.owner = match (&teams, info.name.split_once('/')) {
                (Some(names), Some((owner, _))) if names.contains(&owner.to_ascii_lowercase()) => {
                    "team"
                }
                (Some(_), Some(_)) => "collaborator",
                _ => "shared",
            };
        }
    }
    fn bitbucket(&self, start: &str) -> Result<Vec<Value>> {
        let mut items = vec![];
        let mut path = start.to_string();
        let mut seen = HashSet::new();
        loop {
            ensure!(seen.insert(path.clone()), "{}", t("page_error"));
            let data = self.get(&path)?.0;
            items.extend(array(&data["values"])?.iter().cloned());
            let Some(next) = data["next"].as_str() else {
                break;
            };
            path = next
                .strip_prefix(&self.origin)
                .filter(|s| s.starts_with("/2.0/"))
                .ok_or_else(|| anyhow!("{}", t("page_error")))?
                .to_string();
        }
        Ok(items)
    }
}

fn queries(provider: &str, cloud: bool) -> Result<Vec<(&'static str, bool)>> {
    Ok(match provider{
        "github"=>vec![(if cloud{"/user/repos?affiliation=owner,collaborator,organization_member&visibility=all&sort=full_name&direction=asc"}else{"/api/v3/user/repos?affiliation=owner,collaborator,organization_member&visibility=all&sort=full_name&direction=asc"},false)],
        "gitlab"=>vec![("/api/v4/projects?order_by=id&sort=asc&owned=true",true),("/api/v4/projects?order_by=id&sort=asc&membership=true",false)],
        "gitee"=>vec![("/api/v5/user/repos?affiliation=admin&visibility=all&sort=full_name&direction=asc",false)],
        "gitcode"=>vec![("/api/v5/user/repos?affiliation=owner,collaborator,organization_member,enterprise_member,admin&visibility=all",false)],
        "gitea"=>vec![("/api/v1/user/repos",false)],
        "forgejo"=>vec![("/api/v1/user/repos?sort=updated",false)],
        _=>bail!("{}",t("unsupported")),
    })
}
fn encode(s: &str) -> String {
    percent_encoding::utf8_percent_encode(s, percent_encoding::NON_ALPHANUMERIC).to_string()
}
fn checked(p: &Profile, raw: &str) -> Result<String> {
    let r = remote::parse(raw)?;
    if r.scheme == "ssh" {
        remote::target(raw, p)
    } else {
        remote::target(&format!("{}://{}/{}", r.scheme, r.host, r.path), p)
    }
}
fn collect(api: &Api, p: &Profile, org: &str) -> Result<Vec<(String, Info)>> {
    let mut entries = BTreeMap::<String, Info>::new();
    let mut add =
        |name: &str, url: &str, owner: &'static str, visibility: &'static str| -> Result<()> {
            ensure!(
                !name.is_empty() && !name.contains(char::is_control),
                "{}",
                t("api_error")
            );
            let key = checked(p, url)?;
            let entry = entries.entry(key).or_insert_with(|| Info {
                name: name.into(),
                owner,
                visibility,
            });
            let ranks = ["unknown", "collaborator", "personal", "team"];
            let rank = |v: &str| ranks.iter().position(|r| *r == v);
            if rank(owner) > rank(entry.owner) {
                entry.owner = owner;
            }
            if entry.visibility == "unknown" {
                entry.visibility = visibility;
            }
            Ok(())
        };
    match p.provider.as_str() {
        "bitbucket" if p.host != "bitbucket.org" => {
            // Data Center 与 Cloud 使用不同的路径、分页格式和克隆地址。
            let mut start = 0;
            loop {
                let data = api
                    .get(&format!(
                        "/rest/api/latest/repos?permission=REPO_READ&limit=100&start={start}"
                    ))?
                    .0;
                for row in array(&data["values"])? {
                    let project = string(&row["project"]["key"])?;
                    let slug = string(&row["slug"])?;
                    let name = format!("{project}/{slug}");
                    let vis = match row["public"].as_bool() {
                        Some(true) => "public",
                        Some(false) => "private",
                        None => "unknown",
                    };
                    let owner = if let Some(login) = project.strip_prefix('~') {
                        if login.eq_ignore_ascii_case(&p.account) {
                            "personal"
                        } else {
                            "collaborator"
                        }
                    } else {
                        "team"
                    };
                    let href = array(&row["links"]["clone"])?
                        .iter()
                        .find(|link| (link["name"] == "ssh") == (p.mode == "ssh"))
                        .ok_or_else(invalid)?;
                    add(&name, string(&href["href"])?, owner, vis)?;
                }
                if data["isLastPage"] == true {
                    break;
                }
                start = data["nextPageStart"]
                    .as_u64()
                    .filter(|n| *n > start)
                    .ok_or_else(|| anyhow!("{}", t("page_error")))?;
            }
        }
        "bitbucket" => {
            for item in api.bitbucket("/2.0/user/workspaces?pagelen=100")? {
                let slug = encode(string(&item["workspace"]["slug"])?);
                for entry in api.bitbucket(&format!("/2.0/user/workspaces/{slug}/permissions/repositories?pagelen=100&fields=%2Bvalues.repository.is_private,%2Bvalues.repository.owner.type"))?{
                let row=&entry["repository"];
                let name=string(&row["full_name"])?;
                let owner=relation(&p.account,row,name,false);
                add(name,&format!("https://{}/{name}.git",p.host),if owner=="unknown"{"team"}else{owner},visibility(row))?;
            }
            }
        }
        "azure" => {
            let data = api
                .get(&format!(
                    "/{}/_apis/git/repositories?api-version=7.1&includeHidden=true",
                    encode(org)
                ))?
                .0;
            for row in array(&data["value"])? {
                add(
                    &format!(
                        "{}/{}",
                        string(&row["project"]["name"])?,
                        string(&row["name"])?
                    ),
                    string(&row["remoteUrl"])?,
                    "team",
                    visibility(&row["project"]),
                )?;
            }
        }
        "sourceforge" => {
            let user = api
                .get(&format!("/rest/u/{}/profile", encode(&p.account)))?
                .0;
            for project in array(&user["projects"])? {
                let raw = string(&project["url"])?;
                let path = url::Url::parse(raw)
                    .map(|u| u.path().to_string())
                    .unwrap_or_else(|_| raw.to_string());
                let slug = path
                    .trim_end_matches('/')
                    .strip_prefix("/p/")
                    .filter(|s| profile::identifier(s))
                    .ok_or_else(invalid)?;
                let data = api.get(&format!("/rest/p/{slug}"))?.0;
                for tool in array(&data["tools"])? {
                    if string(&tool["name"])?.eq_ignore_ascii_case("git") {
                        let name = format!(
                            "{}/{}",
                            slug,
                            string(&tool["mount_point"])?.trim_matches('/')
                        );
                        add(
                            &name,
                            &format!("https://git.code.sf.net/p/{name}"),
                            "team",
                            visibility(tool),
                        )?;
                    }
                }
            }
        }
        "gitblit" => {
            let data = api.get("/rpc/?req=LIST_REPOSITORIES")?.0;
            for (path, row) in data.as_object().ok_or_else(invalid)? {
                let owner = if row["owners"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|v| v == &p.account))
                {
                    "personal"
                } else {
                    "unknown"
                };
                let vis = match row["accessRestriction"].as_str() {
                    Some("NONE" | "PUSH") => "public",
                    Some("CLONE" | "VIEW") => "private",
                    _ => "unknown",
                };
                add(path, &format!("{}/r/{path}", api.origin), owner, vis)?;
            }
        }
        _ => {
            for (path, owned) in queries(&p.provider, api.origin == "https://api.github.com")? {
                for row in api.pages(path, &p.provider)? {
                    let name = string(&row["full_name"])
                        .or_else(|_| string(&row["path_with_namespace"]))?;
                    let fields: &[&str] = if p.mode == "ssh" {
                        &["ssh_url", "ssh_url_to_repo"]
                    } else {
                        &["clone_url", "http_url_to_repo", "html_url"]
                    };
                    let base = if p.web_base.is_empty() || p.mode == "ssh" {
                        p.url()
                    } else {
                        p.web_base.clone()
                    };
                    let fallback = format!("{base}/{name}.git");
                    let url = fields
                        .iter()
                        .find_map(|key| row[*key].as_str().filter(|v| !v.is_empty()))
                        .unwrap_or(&fallback);
                    add(
                        name,
                        url,
                        relation(&p.account, &row, name, owned),
                        visibility(&row),
                    )?;
                }
            }
        }
    }
    if p.provider == "gitea" {
        api.classify_gitea(&mut entries);
    }
    let mut entries: Vec<_> = entries.into_iter().collect();
    entries.sort_by_cached_key(|(_, info)| info.name.to_lowercase());
    Ok(entries)
}
pub fn refresh(
    p: &Profile,
    org: &str,
    port: Option<u16>,
    request: auth::TokenRequest,
) -> Result<Vec<Info>> {
    ensure!(p.provider != "custom", "{}", t("unsupported"));
    if p.provider == "azure" {
        ensure!(
            profile::identifier(org) && (p.org.is_empty() || p.org == org),
            "{}",
            t("need_org")
        );
    }
    let origin = Api::origin(p, port)?;
    let fetch = |token: &auth::ApiToken| {
        let headers = authorization(p, request == auth::TokenRequest::Ask, token.value())?;
        let api = Api::new(origin.clone(), headers)?;
        let mut verified = p.clone();
        verified.account = api.verified_login(p)?;
        collect(&api, &verified, org)
    };
    let mut token = auth::ApiToken::obtain(
        p,
        &origin,
        if p.provider == "azure" { org } else { "" },
        request,
    )?;
    let entries = match fetch(&token) {
        Err(err) if err.is::<AccessDenied>() => {
            let unauthorized = matches!(
                err.downcast_ref::<AccessDenied>(),
                Some(AccessDenied::Http(401))
            );
            if let Some(replacement) = token.retry(p, &err, unauthorized)? {
                token = replacement;
                fetch(&token)
            } else {
                Err(err)
            }
        }
        other => other,
    }
    .map_err(|err| {
        if p.provider == "gitea"
            && matches!(
                err.downcast_ref::<AccessDenied>(),
                Some(AccessDenied::Http(403))
            )
        {
            err.context(t("gitea_scope").to_owned() + " (HTTP 403)")
        } else {
            err
        }
    })?;
    token.save(p)?;
    let rows: Vec<_> = entries
        .iter()
        .map(|(url, info)| (url, &info.name))
        .collect();
    let cache = json!({"profile":auth::namespace(p),"rows":rows});
    profile::locked(&p.cache(), |tmp| {
        Ok(fs::write(tmp, serde_json::to_vec(&cache)?)?)
    })?;
    Ok(entries.into_iter().map(|(_, info)| info).collect())
}
pub fn lookup(p: &Profile, account_number: usize, number: usize) -> Result<String> {
    let missing = || anyhow!(tr!("list_first", account_number));
    let data: Value = serde_json::from_slice(&fs::read(p.cache()).map_err(|_| missing())?)
        .map_err(|_| missing())?;
    ensure!(
        data["profile"] == auth::namespace(p),
        "{}",
        tr!("list_first", account_number)
    );
    let rows = data["rows"].as_array().ok_or_else(missing)?;
    ensure!(number > 0 && number <= rows.len(), "{}", t("repo_number"));
    checked(p, string(&rows[number - 1][0])?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::PLATFORMS;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
    };

    fn profile(provider: &str, host: &str) -> Profile {
        serde_json::from_value(json!({"id":1,"name":"Alice","email":"a@b","account":"alice","note":"","host":host,"provider":provider,"protocol":"https","mode":"existing"})).unwrap()
    }
    #[test]
    fn api_port_changes_only_the_port_of_an_ssh_profiles_web_url() {
        let mut p = profile("gitee", "git.example.org");
        p.web_base = "https://git.example.org/team/scm".into();
        assert!(Api::origin(&p, Some(8080)).is_err());
        p.mode = "ssh".into();
        p.protocol = "ssh".into();
        p.host = "git.example.org:2222".into();
        assert!(Api::origin(&p, Some(0)).is_err());
        for scheme in ["https", "http"] {
            p.web_base = format!("{scheme}://git.example.org:8081/team/scm");
            assert_eq!(Api::origin(&p, None).unwrap(), p.web_base);
            assert_eq!(
                Api::origin(&p, Some(8443)).unwrap(),
                format!("{scheme}://git.example.org:8443/team/scm")
            );
        }
        p.web_base.clear();
        assert_eq!(
            Api::origin(&p, Some(8443)).unwrap(),
            "https://git.example.org:8443"
        );
        p.provider = "github".into();
        p.host = "github.com".into();
        assert_eq!(Api::origin(&p, None).unwrap(), "https://api.github.com");
    }
    #[test]
    fn api_authentication_matches_provider_and_token_source() {
        for (provider, mode, once, expected) in [
            ("gitee", "password", false, "Bearer fixture"),
            ("github", "browser", false, "Bearer fixture"),
            ("gitea", "ssh", false, "token fixture"),
            ("forgejo", "browser", false, "Bearer fixture"),
            ("forgejo", "browser", true, "token fixture"),
            ("gitblit", "password", false, "Basic YWxpY2U6Zml4dHVyZQ=="),
            ("azure", "token", false, "Basic YWxpY2U6Zml4dHVyZQ=="),
            ("azure", "browser", false, "Bearer fixture"),
            ("bitbucket", "browser", true, "Basic YWxpY2U6Zml4dHVyZQ=="),
        ] {
            let mut p = profile(provider, "example.org");
            p.mode = mode.into();
            let header = authorization(&p, once, "fixture").unwrap();
            assert!(header.is_sensitive());
            assert_eq!(header, expected);
        }
    }
    #[test]
    fn all_ten_protocol_roundtrips() {
        for (provider, _, host) in PLATFORMS.into_iter().take(10) {
            let host = if host.is_empty() {
                "self.example.org"
            } else {
                host
            };
            let web = profile(provider, host);
            let mut ssh = web.clone();
            ssh.mode = "ssh".into();
            ssh.protocol = "ssh".into();
            ssh.host = remote::normalize(host, provider, "ssh");
            let path = match provider {
                "azure" => "org/proj/_git/test",
                "gitblit" => "r/org/demo.git",
                "sourceforge" => "p/proj/code",
                _ => "org/demo.git",
            };
            let address = format!("https://{host}/{path}");
            let target = remote::target(&address, &ssh).unwrap();
            if provider == "azure" {
                assert_eq!(target, "git@ssh.dev.azure.com:v3/org/proj/test");
            }
            if provider == "gitblit" {
                assert_eq!(target, "ssh://git@self.example.org:29418/org/demo.git");
            }
            assert_eq!(remote::target(&target, &web).unwrap(), address);
        }
    }
    #[test]
    fn ownership_and_visibility_are_independent() {
        let team = json!({"owner":{"type":"Organization"},"private":true});
        assert_eq!(relation("alice", &team, "alice/demo", false), "team");
        assert_eq!(visibility(&team), "private");
        let other = json!({"namespace":{"kind":"user","path":"bob"},"visibility":"internal"});
        assert_eq!(relation("alice", &other, "bob/demo", false), "collaborator");
        assert_eq!(visibility(&other), "internal");
        assert_eq!(relation("alice", &other, "bob/demo", true), "personal");
        assert_eq!(visibility(&json!({})), "unknown");
    }
    // 模拟各平台 REST 响应。测试客户端只连接临时回环地址。
    fn fixture(replies: Vec<(&'static str, Value, &'static str)>) -> (Api, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            for (path, row, header) in replies {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = BufReader::new(&stream);
                let mut first = String::new();
                buf.read_line(&mut first).unwrap();
                assert!(first.contains(path), "{first}");
                for l in buf.lines() {
                    if l.unwrap().is_empty() {
                        break;
                    }
                }
                let data = row.to_string();
                write!(stream,"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: application/json\r\n{header}Content-Length: {}\r\n\r\n{data}",data.len()).unwrap();
            }
        });
        (
            Api {
                origin,
                http: Client::builder()
                    .timeout(Duration::from_secs(4))
                    .no_proxy()
                    .build()
                    .unwrap(),
            },
            handle,
        )
    }
    #[test]
    fn all_catalog_adapters() {
        for (provider, _, host) in PLATFORMS.into_iter().take(10) {
            let mut user = profile(
                provider,
                if host.is_empty() {
                    "self.example.org"
                } else {
                    host
                },
            );
            let row = json!([{"full_name":"alice/project","owner":{"type":"User"},"private":true}]);
            let replies = match provider {
                "bitbucket" => vec![
                    (
                        "/2.0/user/workspaces?",
                        json!({"values":[{"workspace":{"slug":"org"}}]}),
                        "",
                    ),
                    (
                        "/org/permissions/",
                        json!({"values":[{"repository":{"full_name":"org/test","is_private":true}}]}),
                        "",
                    ),
                ],
                "sourceforge" => vec![
                    (
                        "/rest/u/alice",
                        json!({"projects":[{"url":"/p/proj/"}]}),
                        "",
                    ),
                    (
                        "/rest/p/proj",
                        json!({"tools":[{"name":"git","mount_point":"code"}]}),
                        "",
                    ),
                ],
                "azure" => vec![(
                    "/org/_apis/git/repositories",
                    json!({"value":[{"project":{"name":"project","visibility":"private"},"name":"code","remoteUrl":"https://org@dev.azure.com/org/project/_git/code"}]}),
                    "",
                )],
                "gitblit" => vec![(
                    "LIST_REPOSITORIES",
                    json!({"demo.git":{"owners":["alice"],"accessRestriction":"CLONE"}}),
                    "",
                )],
                "gitlab" => vec![
                    ("owned=true", row.clone(), ""),
                    ("membership=true", row, ""),
                ],
                "github" => vec![
                    (
                        "collaborator,organization_member",
                        row.clone(),
                        "X-Next-Page: 2\r\n",
                    ),
                    ("page=2", json!([]), ""),
                ],
                "gitee" | "gitcode" => vec![("/api/v5/user/repos", row, "")],
                _ => vec![("/api/v1/user/repos", row, "X-Total-Count: 1\r\n")],
            };
            let (api, handle) = fixture(replies);
            if provider == "gitblit" {
                user.host = api.origin.trim_start_matches("http://").into();
                user.protocol = "http".into();
            }
            let result = collect(&api, &user, "org").unwrap();
            handle.join().unwrap();
            assert_eq!(result.len(), 1, "{provider}");
            assert!(!result[0].0.contains('@'));
        }
    }
    #[test]
    fn bitbucket_datacenter_catalog() {
        let p = profile("bitbucket", "git.example.org");
        let (api, handle) = fixture(vec![
            (
                "/rest/api/latest/repos?",
                json!({"values":[{"project":{"key":"A"},"slug":"demo","public":false,"links":{"clone":[{"name":"http","href":"https://git.example.org/scm/A/demo.git"}]}}],"isLastPage":false,"nextPageStart":6}),
                "",
            ),
            ("start=6", json!({"values":[],"isLastPage":true}), ""),
        ]);
        let out = collect(&api, &p, "").unwrap();
        handle.join().unwrap();
        assert_eq!(out[0].1.name, "A/demo");
        assert_eq!(out[0].1.visibility, "private");
    }
    #[test]
    fn verified_catalog_checks_the_platform_login_before_listing() {
        for (provider, path) in [
            ("github", "/api/v3/user"),
            ("gitee", "/api/v5/user"),
            ("gitea", "/api/v1/user"),
        ] {
            let mut p = profile(provider, "git.example.org");
            let (api, task) = fixture(vec![
                (path, json!({"login":"ALICE"}), ""),
                (path, json!({"login":"bob","name":"alice"}), ""),
                (
                    path,
                    json!({"login":"alice","email":"alice@example.org"}),
                    "",
                ),
                (path, json!({"message":"unauthorized","code":40001}), ""),
            ]);
            assert_eq!(api.verified_login(&p).unwrap(), "ALICE");
            assert_eq!(
                api.verified_login(&p).unwrap_err().to_string(),
                t("api_wrong_account")
            );
            p.account = "Alice@example.org".into();
            assert_eq!(api.verified_login(&p).unwrap(), "alice");
            assert!(api.verified_login(&p).is_err());
            task.join().unwrap();
        }
    }
    #[test]
    fn gitee_uses_real_clone_urls_and_accepts_single_quoted_next_links() {
        let p = profile("gitee", "gitee.com");
        let (api, task) = fixture(vec![
            (
                "page=1&per_page=100",
                json!([{
                    "id":1, "full_name":"lab/demo", "name":"Demo Project",
                    "html_url":"https://gitee.com/lab/demo.git", "namespace":{"type":"enterprise","path":"lab"},
                    "private":true
                }]),
                "Link: <https://gitee.com/api/v5/user/repos?page=2>; rel='next'\r\n",
            ),
            (
                "page=2&per_page=100",
                json!([{"id":2,"full_name":"alice/test"}]),
                "total_page: 3\r\n",
            ),
            (
                "page=3&per_page=100",
                json!([{"id":3,"full_name":"alice/test2"}]),
                "total_page: 3\r\n",
            ),
        ]);
        let out = collect(&api, &p, "").unwrap();
        task.join().unwrap();
        assert_eq!(out.len(), 3);
        assert_eq!(out[2].0, "https://gitee.com/lab/demo.git");
        assert_eq!(out[2].1.owner, "team");
        assert_eq!(out[2].1.visibility, "private");
    }
    #[test]
    fn gitea_handles_capped_pages_and_optional_membership_data() {
        let p = profile("gitea", "git.example.org");
        let (api, task) = fixture(vec![
            (
                "/api/v1/user/repos?page=1&limit=100",
                json!([{"full_name":"alice/one"}]),
                "",
            ),
            (
                "page=2&limit=100",
                json!([{"full_name":"bob/one"}]),
                "X-Total-Count: 3\r\n",
            ),
            (
                "page=3&limit=100",
                json!([{"full_name":"lab/one"}]),
                "X-Total-Count: 3\r\n",
            ),
            (
                "/api/v1/user/orgs?page=1",
                json!([{"username":"Lab"}]),
                "X-Total-Count: 1\r\n",
            ),
        ]);
        let out = collect(&api, &p, "").unwrap();
        task.join().unwrap();
        assert_eq!(
            out.iter().map(|(_, info)| info.owner).collect::<Vec<_>>(),
            ["personal", "collaborator", "team"]
        );
        let (api, task) = fixture(vec![
            ("/api/v1/user/repos?", json!([{"full_name":"lab/one"}]), ""),
            ("page=2", json!([]), ""),
            ("/api/v1/user/orgs?", json!({"message":"restricted"}), ""),
        ]);
        let out = collect(&api, &p, "").unwrap();
        assert_eq!(out[0].1.owner, "shared");
        task.join().unwrap();
    }
    #[test]
    fn repeated_page_ids_fail_even_when_metadata_changes() {
        let (api, task) = fixture(vec![
            ("page=1", json!([{"id":1,"stars":1}]), ""),
            ("page=2", json!([{"id":2}]), ""),
            ("page=3", json!([{"id":1,"stars":2}]), ""),
        ]);
        assert_eq!(
            api.pages("/api/v1/user/repos", "gitea")
                .unwrap_err()
                .to_string(),
            t("page_error")
        );
        task.join().unwrap();
    }
    #[test]
    fn reject_foreign_urls_and_pagination() {
        let p = profile("github", "github.com");
        assert!(checked(&p, "https://example.org/a.git").is_err());
        let (api, handle) = fixture(vec![(
            "/2.0/",
            json!({"values":[],"next":"https://example.org/2.0/user"}),
            "",
        )]);
        assert!(api.bitbucket("/2.0/user").is_err());
        handle.join().unwrap();
    }
}
