use super::{failure, Secret};
use crate::{auth::pause, i18n::t, menu, ui};
use anyhow::{anyhow, ensure, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use sha2::{Digest, Sha256};
use std::{
    io::{self, IsTerminal, Read, Write},
    net::{TcpListener, TcpStream},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use url::Url;
use zeroize::Zeroizing;

fn nonce() -> Result<Secret> {
    let mut bytes = Zeroizing::new([0; 32]);
    getrandom::fill(bytes.as_mut()).map_err(|_| failure())?;
    Ok(Zeroizing::new(URL_SAFE_NO_PAD.encode(*bytes)))
}

fn launch(url: &Url) -> Result<Child> {
    #[cfg(target_os = "macos")]
    let mut cmd = Command::new("open");
    #[cfg(windows)]
    let mut cmd = {
        let mut cmd = Command::new("rundll32.exe");
        cmd.arg("url.dll,FileProtocolHandler");
        cmd
    };
    #[cfg(not(any(target_os = "macos", windows)))]
    let mut cmd = Command::new("xdg-open");
    cmd.arg(url.as_str())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| anyhow!("{}", t("gitee_browser")))
}

enum Reply {
    Ticket(Secret),
    Denied,
}

// 不接受其他本机服务的转发、重复参数或来自前一次登录的回调。
fn parse(request: &httparse::Request<'_, '_>, host: &str, state: &str) -> Option<Reply> {
    let mut hosts = request
        .headers
        .iter()
        .filter(|h| h.name.eq_ignore_ascii_case("Host"));
    if request.method != Some("GET")
        || hosts.next()?.value != host.as_bytes()
        || hosts.next().is_some()
    {
        return None;
    }
    let query = request.path?.strip_prefix("/callback?")?;
    let mut matched = false;
    let mut result = None;
    for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
        match key.as_ref() {
            "state" if !matched && value == state => matched = true,
            "code"
                if result.is_none()
                    && value.len() == 43
                    && value
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') =>
            {
                result = Some(Reply::Ticket(Zeroizing::new(value.into_owned())));
            }
            "error" if result.is_none() && value == "access_denied" => result = Some(Reply::Denied),
            _ => return None,
        }
    }
    result.filter(|_| matched)
}

fn receive(stream: &mut TcpStream, host: &str, state: &str) -> Option<Reply> {
    let mut buf = Zeroizing::new([0; 8192]);
    let mut len = 0;
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        stream
            .set_read_timeout(Some(deadline.checked_duration_since(Instant::now())?))
            .ok()?;
        let n = stream.read(&mut buf[len..]).ok()?;
        if n == 0 {
            return None;
        }
        len += n;
        let mut headers = [httparse::EMPTY_HEADER; 64];
        let mut request = httparse::Request::new(&mut headers);
        if request.parse(&buf[..len]).ok()?.is_complete() {
            return parse(&request, host, state);
        }
    }
}

fn respond(mut stream: TcpStream, host: &str, state: &str) -> Option<Reply> {
    let result = receive(&mut stream, host, state);
    let (status, text) = if result.is_some() {
        ("200 OK", t("gitee_return"))
    } else {
        ("400 Bad Request", "")
    };
    let _ = stream.set_write_timeout(Some(Duration::from_secs(1)));
    let _ = write!(stream, "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Type: text/plain; charset=utf-8\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; frame-ancestors 'none'\r\nContent-Length: {}\r\n\r\n{text}", text.len());
    result
}

fn wait(listener: TcpListener, host: &str, state: &str, mut child: Child) -> Result<Secret> {
    let interactive = io::stdin().is_terminal();
    let _terminal = interactive.then(menu::raw).transpose()?;
    let deadline = Instant::now() + Duration::from_secs(300);
    loop {
        ensure!(Instant::now() < deadline, "{}", t("timeout"));
        ensure!(
            !child.try_wait()?.is_some_and(|s| !s.success()),
            "{}",
            t("gitee_browser")
        );
        match listener.accept() {
            Ok((stream, _)) => match respond(stream, host, state) {
                Some(Reply::Ticket(ticket)) => return Ok(ticket),
                Some(Reply::Denied) => anyhow::bail!("{}", t("cancelled")),
                None => (),
            },
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => (),
            Err(e) => return Err(e.into()),
        }
        pause(interactive)?;
    }
}

pub(super) struct GrantCode {
    pub ticket: Secret,
    pub verifier: Secret,
    pub redirect: String,
}

pub(super) fn authorize(origin: &str) -> Result<GrantCode> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    let host = listener.local_addr()?.to_string();
    let redirect = format!("http://{host}/callback");
    let state = nonce()?;
    let verifier = nonce()?;
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let mut url = Url::parse(&format!("{origin}/oauth/gitee/authorize"))?;
    url.query_pairs_mut()
        .append_pair("client_id", "git-switch")
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", &redirect)
        .append_pair("state", &state)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256");
    ui::note(tr!("waiting", "gitee.com"));
    let ticket = wait(listener, &host, &state, launch(&url)?)?;
    Ok(GrantCode {
        ticket,
        verifier,
        redirect,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(raw: &str) -> Option<Reply> {
        let mut headers = [httparse::EMPTY_HEADER; 10];
        let mut req = httparse::Request::new(&mut headers);
        assert!(req.parse(raw.as_bytes()).unwrap().is_complete());
        parse(&req, "127.0.0.1:50000", "expected")
    }

    #[test]
    fn callback_matches_one_state_host_and_grant() {
        let code = "x".repeat(43);
        let raw = format!(
            "GET /callback?state=expected&code={code} HTTP/1.1\r\nHost: 127.0.0.1:50000\r\n\r\n"
        );
        assert!(matches!(check(&raw), Some(Reply::Ticket(ticket)) if *ticket == code));
        assert!(matches!(
            check(&raw.replace(&format!("code={code}"), "error=access_denied")),
            Some(Reply::Denied)
        ));
        for bad in [
            raw.replace("expected", "other"),
            raw.replace("state=", "state=expected&state="),
            raw.replace("code=", "error=access_denied&code="),
            raw.replace("GET", "POST"),
            raw.replace("127.0.0.1", "localhost"),
            raw.replace("Host:", "Host: other\r\nHost:"),
            raw.replace("/callback?", "/other?"),
            raw.replace(&code, "a%0Ab"),
        ] {
            assert!(check(&bad).is_none());
        }
    }
}
