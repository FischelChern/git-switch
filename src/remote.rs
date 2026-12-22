use crate::{
    i18n::t,
    profile::{identifier, Profile},
};
use anyhow::{anyhow, bail, ensure, Result};

fn valid_host(host: &str) -> bool {
    let (name, port) = host
        .split_once(':')
        .map_or((host, None), |(a, b)| (a, Some(b)));
    identifier(name)
        && name.as_bytes()[0].is_ascii_alphanumeric()
        && port.is_none_or(|v| v.parse::<u16>().is_ok_and(|p| p > 0 && p.to_string() == v))
}

pub fn endpoint(raw: &str, mode: &str) -> Result<(String, String)> {
    let fallback = if mode == "ssh" { "ssh" } else { "https" };
    let (scheme, domain) = raw.split_once("://").unwrap_or((fallback, raw));
    let host = domain
        .strip_suffix('/')
        .unwrap_or(domain)
        .to_ascii_lowercase();
    ensure!(valid_host(&host), "{}", t("host_only"));
    ensure!(
        match mode {
            "ssh" => scheme == "ssh",
            "browser" => scheme == "https",
            _ => matches!(scheme, "https" | "http"),
        },
        "{}",
        t("bad_protocol")
    );
    Ok((scheme.into(), host))
}
pub fn server(raw: &str, mode: &str) -> Result<(String, String)> {
    let bare = raw
        .split_once("://")
        .map_or(raw, |(_, v)| v)
        .trim_end_matches('/');
    if bare.contains(['/', '@']) {
        let remote = parse(raw)?;
        if mode == "ssh" || remote.scheme == "ssh" {
            endpoint(&remote.host, mode)
        } else {
            endpoint(&format!("{}://{}", remote.scheme, remote.host), mode)
        }
    } else {
        endpoint(raw, mode)
    }
}
// 自建服务的 Web 基址可以带端口和上下文路径，SSH 连接使用独立端口。
pub fn connection(raw: &str, mode: &str, custom: bool) -> Result<(String, String, String)> {
    if custom && (raw.starts_with("https://") || raw.starts_with("http://")) {
        let url = url::Url::parse(raw).map_err(|_| anyhow!("{}", t("bad_host")))?;
        ensure!(
            url.username().is_empty()
                && url.password().is_none()
                && url.fragment().is_none()
                && url.query().is_none()
                && !raw.contains(char::is_whitespace),
            "{}",
            t("host_only")
        );
        let domain = url.host_str().ok_or_else(|| anyhow!("{}", t("bad_host")))?;
        let server = match url.port() {
            Some(port) => format!("{domain}:{port}"),
            None => domain.to_string(),
        };
        let path = url.path().trim_end_matches('/');
        let path = if path.ends_with(".git") { "" } else { path };
        let web = format!("{}://{server}{path}", url.scheme());
        let (scheme, host) = if mode == "ssh" {
            endpoint(domain, mode)?
        } else {
            endpoint(&format!("{}://{server}", url.scheme()), mode)?
        };
        let base = if !path.is_empty()
            || mode == "ssh" && (url.port().is_some() || url.scheme() == "http")
        {
            web
        } else {
            String::new()
        };
        return Ok((scheme, host, base));
    }
    let (scheme, host) = server(raw, mode)?;
    Ok((scheme, host, String::new()))
}
pub fn normalize(host: &str, provider: &str, mode: &str) -> String {
    if provider == "azure" && matches!(host, "dev.azure.com" | "ssh.dev.azure.com") {
        if mode == "ssh" {
            "ssh.dev.azure.com".into()
        } else {
            "dev.azure.com".into()
        }
    } else if provider == "bitbucket"
        && mode == "ssh"
        && host != "bitbucket.org"
        && !host.contains(':')
    {
        format!("{host}:7999")
    } else if provider == "gitblit" && mode == "ssh" && !host.contains(':') {
        format!("{host}:29418")
    } else {
        host.into()
    }
}
pub struct Remote<'a> {
    pub scheme: &'a str,
    pub host: String,
    user: &'a str,
    pub path: &'a str,
}

pub fn parse(raw: &str) -> Result<Remote<'_>> {
    let invalid = || anyhow!("{}", t("bad_remote"));
    ensure!(
        !raw.contains(['\\', '?', '#'])
            && !raw.chars().any(|c| c.is_whitespace() || c.is_control()),
        "{}",
        t("bad_remote")
    );
    let (scheme, auth, path) = if let Some((s, rest)) = raw.split_once("://") {
        ensure!(matches!(s, "ssh" | "http" | "https"), "{}", t("bad_remote"));
        let (a, path) = rest.split_once('/').ok_or_else(invalid)?;
        (s, a, path)
    } else {
        let (a, path) = raw.split_once(':').ok_or_else(invalid)?;
        ensure!(a.len() > 1, "{}", t("bad_remote"));
        ("ssh", a, path)
    };
    let (user, host) = auth.rsplit_once('@').unwrap_or(("", auth));
    ensure!(!user.contains([':', '@']), "{}", t("secret_url"));
    ensure!(
        valid_host(host) && !path.trim_matches('/').is_empty(),
        "{}",
        t("bad_remote")
    );
    Ok(Remote {
        scheme,
        host: host.to_ascii_lowercase(),
        user,
        path,
    })
}

pub fn target(raw: &str, p: &Profile) -> Result<String> {
    let Remote {
        scheme,
        mut host,
        user,
        path,
    } = parse(raw)?;
    let mut path = path.to_string();
    let ssh = p.mode == "ssh";
    let prefix = p
        .web_base
        .split_once("://")
        .and_then(|(_, tail)| tail.split_once('/'))
        .map(|(_, rest)| format!("{rest}/"))
        .unwrap_or_default();
    if scheme != "ssh" && ssh && !prefix.is_empty() {
        path = path.strip_prefix(&prefix).unwrap_or(&path).into();
    }
    if p.provider == "azure" && matches!(host.as_str(), "dev.azure.com" | "ssh.dev.azure.com") {
        let parts: Vec<_> = path.split('/').collect();
        let (org, project, repo) = match parts.as_slice() {
            ["v3", o, pr, r] if scheme == "ssh" => (*o, *pr, *r),
            [o, pr, "_git", r] if scheme != "ssh" => (*o, *pr, *r),
            _ => bail!("{}", t("azure_url")),
        };
        ensure!(
            p.org.is_empty() || org.eq_ignore_ascii_case(&p.org),
            "{}",
            t("org_mismatch")
        );
        path = if ssh {
            format!("v3/{org}/{project}/{repo}")
        } else {
            format!("{org}/{project}/_git/{repo}")
        };
        host = normalize(&host, &p.provider, &p.mode);
    } else if p.provider == "gitblit" || (p.provider == "bitbucket" && p.host != "bitbucket.org") {
        let segment = if p.provider == "gitblit" {
            "r/"
        } else {
            "scm/"
        };
        if scheme == "ssh" && !ssh {
            path = format!("{segment}{path}");
        }
        if scheme != "ssh" && ssh {
            path = path.strip_prefix(segment).unwrap_or(&path).into();
        }
    } else if p.provider == "sourceforge" {
        path = path.trim_start_matches('/').into();
    }
    ensure!(
        host.split(':').next() == p.host.split(':').next(),
        "{}",
        t("host_mismatch")
    );
    ensure!(
        scheme != p.protocol || host == p.host,
        "{}",
        t("port_mismatch")
    );
    if ssh {
        if scheme == "ssh" && user == p.ssh_user {
            return Ok(raw.into());
        }
        if p.host.contains(':') || raw.starts_with("ssh://") || p.provider == "sourceforge" {
            return Ok(format!("ssh://{}@{}/{path}", p.ssh_user, p.host));
        }
        return Ok(format!("{}@{}:{path}", p.ssh_user, p.host));
    }
    if scheme == p.protocol && (user.is_empty() || user == p.login_name()) {
        return Ok(raw.into());
    }
    if scheme == "ssh" && !prefix.is_empty() {
        path = format!("{prefix}{path}");
    }
    Ok(format!("{}/{path}", p.url()))
}
