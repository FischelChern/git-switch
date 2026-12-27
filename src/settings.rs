use crate::{
    auth, consent,
    i18n::{self, t, LANGUAGES},
    menu,
    profile::{self, config_dir, home, Accounts},
    ui, VERSION,
};
use anyhow::{anyhow, bail, ensure, Result};
use reqwest::{blocking::Client, redirect::Policy};
use semver::Version;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs, io::Read, path::PathBuf, process::Command, time::Duration};

const REPO: &str = "FischelChern/git-switch";
const NPM: &str = "@fischelchern/git-switch";
const LIMIT: u64 = 64 * 1024 * 1024;

fn language(code: Option<&str>) -> Result<bool> {
    let index = if let Some(code) = code {
        LANGUAGES
            .iter()
            .position(|l| l.0 == code)
            .ok_or_else(|| anyhow!("{}", t("invalid_language")))?
    } else {
        let titles = LANGUAGES
            .iter()
            .enumerate()
            .map(|(i, &(code, name, _))| {
                let marker = if i == i18n::current() { "•" } else { " " };
                // 让终端按首个强方向字符从左排版，避免编号和箭头随阿拉伯文右移。
                let prefix = if code == "ar" { "Arabic · " } else { "" };
                format!("{marker} {prefix}{name}")
            })
            .collect::<Vec<_>>();
        let n = menu::choose(t("language"), &titles, i18n::current())?;
        if n == 0 {
            return Ok(false);
        }
        n - 1
    };
    let (code, name, _) = LANGUAGES[index];
    profile::locked(&config_dir().join("settings.json"), |tmp| {
        Ok(fs::write(tmp, json!({"language":code}).to_string())?)
    })?;
    ui::success(i18n::format_message(
        &i18n::messages(index)["language_saved"],
        &[name.into()],
    ));
    Ok(true)
}

enum Installation {
    Cargo(PathBuf),
    Npm,
}
fn npm() -> &'static str {
    if cfg!(windows) {
        "npm.cmd"
    } else {
        "npm"
    }
}
fn installation() -> Result<Installation> {
    let exe = env::current_exe()?.canonicalize()?;
    let dir = exe.parent().unwrap();
    let root = dir.parent().ok_or_else(|| anyhow!("{}", t("no_manager")))?;
    if dir.ends_with("native") && root.ends_with("bin") {
        let result = Command::new(npm())
            .args(["root", "-g"])
            .current_dir(home())
            .output()?;
        let path = PathBuf::from(String::from_utf8(result.stdout)?.trim())
            .join(NPM)
            .join("bin/native");
        if result.status.success() && path.canonicalize().is_ok_and(|p| p == dir) {
            return Ok(Installation::Npm);
        }
    }
    if dir.ends_with("bin") {
        if let Ok(bytes) = fs::read(root.join(".crates2.json")) {
            let doc: Value = serde_json::from_slice(&bytes)?;
            if doc["installs"].as_object().is_some_and(|installs| {
                installs.iter().any(|(k, v)| {
                    k.starts_with("git-switch ")
                        && ["git-switch", "gits"].iter().all(|name| {
                            let bin = format!("{name}{}", env::consts::EXE_SUFFIX);
                            dir.join(&bin).is_file()
                                && v["bins"]
                                    .as_array()
                                    .is_some_and(|bins| bins.iter().any(|v| v == &bin))
                        })
                })
            }) {
                return Ok(Installation::Cargo(root.into()));
            }
        }
    }
    bail!("{}", t("no_manager"))
}
fn remove_program(manager: Installation) -> Result<()> {
    let (program, args) = match manager {
        Installation::Npm => (
            npm(),
            vec![
                "uninstall".into(),
                "-g".into(),
                "--ignore-scripts".into(),
                NPM.into(),
            ],
        ),
        Installation::Cargo(root) => (
            "cargo",
            vec![
                "uninstall".to_owned(),
                "--root".into(),
                root.to_string_lossy().into_owned(),
                "git-switch".into(),
            ],
        ),
    };
    #[cfg(windows)]
    {
        // 等正在运行的 exe 退出后，交给原安装工具清理两个入口。
        let script = r#"$p=Get-Process -Id $env:GITS_PID -ErrorAction SilentlyContinue
if ($p) { $p.WaitForExit() }
$params = ConvertFrom-Json $env:GITS_ARGS
& $env:GITS_INSTALLER @params
exit $LASTEXITCODE"#;
        Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .current_dir(home())
            .env("GITS_PID", std::process::id().to_string())
            .env("GITS_INSTALLER", program)
            .env("GITS_ARGS", serde_json::to_string(&args)?)
            .spawn()?;
        ui::note(t("pending"));
    }
    #[cfg(not(windows))]
    {
        ensure!(
            Command::new(program)
                .args(args)
                .current_dir(home())
                .status()?
                .success(),
            "{}",
            t("manager_error")
        );
        ui::success(t("uninstalled"));
    }
    Ok(())
}
fn uninstall() -> Result<bool> {
    ui::note(t("uninstall_note"));
    let mut initial = 0;
    loop {
        let n = menu::choose(
            t("uninstall"),
            &[t("keep").into(), t("purge").into()],
            initial,
        )?;
        match confirm_uninstall(n) {
            Err(err) if err.is::<crate::input::Back>() => initial = n - 1,
            result => return result,
        }
    }
}
fn confirm_uninstall(n: usize) -> Result<bool> {
    if n == 0 {
        return Ok(false);
    }
    let manager = installation()?;
    if n == 2 {
        let mut db = Accounts::load()?;
        consent(&tr!("purge_confirm", db.profiles.len()), false)?;
        db.change(|db| {
            for p in &db.profiles {
                auth::erase(p)?;
                profile::remove(&p.cache())?;
            }
            db.profiles.clear();
            Ok(())
        })?;
        crate::projects::clear()?;
        profile::remove(&config_dir().join("settings.json"))?;
        ui::success(t("purged"));
    } else {
        consent(t("keep"), false)?;
    }
    remove_program(manager)?;
    Ok(true)
}

struct Release {
    version: Version,
    url: String,
    digest: String,
}
fn invalid() -> anyhow::Error {
    anyhow!("{}", t("bad_release"))
}
fn asset() -> String {
    format!(
        "git-switch-{}-{}{}",
        env::consts::OS,
        env::consts::ARCH,
        env::consts::EXE_SUFFIX
    )
}
fn release(data: &Value) -> Result<Option<Release>> {
    ensure!(
        data["prerelease"] != true && data["draft"] != true,
        "{}",
        t("bad_release")
    );
    let tag = data["tag_name"].as_str().ok_or_else(invalid)?;
    let version = Version::parse(tag.strip_prefix('v').unwrap_or(tag)).map_err(|_| invalid())?;
    ensure!(
        version.pre.is_empty() && version.build.is_empty(),
        "{}",
        t("bad_release")
    );
    if version <= Version::parse(VERSION)? {
        return Ok(None);
    }
    let name = asset();
    let url = format!("https://github.com/{REPO}/releases/download/{tag}/{name}");
    let item = data["assets"]
        .as_array()
        .and_then(|a| {
            a.iter()
                .find(|v| v["name"] == name && v["browser_download_url"] == url)
        })
        .ok_or_else(invalid)?;
    let digest = item["digest"]
        .as_str()
        .and_then(|v| v.strip_prefix("sha256:"))
        .filter(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(invalid)?;
    Ok(Some(Release {
        version,
        url,
        digest: digest.to_ascii_lowercase(),
    }))
}
fn client() -> Result<Client> {
    Ok(Client::builder()
        .timeout(Duration::from_secs(60))
        .user_agent(format!("git-switch/{VERSION}"))
        .redirect(Policy::custom(|attempt| {
            let url = attempt.url();
            if attempt.previous().len() < 5
                && url.scheme() == "https"
                && matches!(
                    url.host_str(),
                    Some(
                        "github.com"
                            | "api.github.com"
                            | "release-assets.githubusercontent.com"
                            | "objects.githubusercontent.com"
                            | "github-releases.githubusercontent.com"
                    )
                )
            {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()?)
}
fn latest(http: &Client) -> Result<Option<Value>> {
    let path = format!("repos/{REPO}/releases/latest");
    let resp = http
        .get(format!("https://api.github.com/{path}"))
        .send()
        .map_err(|_| anyhow!("{}", t("network_error")))?;
    let status = resp.status().as_u16();
    if status == 404 {
        return Ok(None);
    }
    if matches!(status, 403 | 429) {
        if let Ok(output) = Command::new("gh")
            .args(["api", "--hostname", "github.com", "--include", &path])
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
            if text
                .lines()
                .next()
                .is_some_and(|s| s.starts_with("HTTP/") && s.contains(" 404 "))
            {
                return Ok(None);
            }
            if output.status.success() {
                if let Some((_, body)) = text.split_once("\n\n") {
                    return Ok(Some(serde_json::from_str(body)?));
                }
            }
        }
    }
    ensure!(status == 200, "{}", tr!("github_error", status));
    Ok(Some(resp.json().map_err(|_| invalid())?))
}
fn verify(bytes: &[u8], release: &Release) -> Result<()> {
    ensure!(
        bytes.len() as u64 <= LIMIT && format!("{:x}", Sha256::digest(bytes)) == release.digest,
        "{}",
        t("bad_release")
    );
    Ok(())
}
fn replace(manager: Installation, bytes: &[u8], release: &Release) -> Result<()> {
    verify(bytes, release)?;
    let exe = env::current_exe()?;
    let dir = exe.parent().unwrap();
    let tmp = tempfile::tempdir_in(dir)?;
    let new = tmp.path().join(asset());
    fs::write(&new, bytes)?;
    fs::set_permissions(&new, fs::metadata(&exe)?.permissions())?;
    let out = Command::new(&new).arg("--version").output()?;
    ensure!(
        out.status.success()
            && String::from_utf8_lossy(&out.stdout).trim()
                == format!("git-switch {} (Rust)", release.version),
        "{}",
        t("bad_release")
    );
    if matches!(manager, Installation::Cargo(_)) {
        let other = if exe.file_stem().is_some_and(|s| s == "gits") {
            "git-switch"
        } else {
            "gits"
        };
        let alias = dir.join(format!("{other}{}", env::consts::EXE_SUFFIX));
        let backup = tmp.path().join("backup");
        let copy = tmp.path().join("copy");
        fs::copy(&new, &copy)?;
        fs::copy(&alias, &backup)?;
        fs::rename(copy, &alias)?;
        if let Err(e) = self_replace::self_replace(&new) {
            fs::rename(backup, alias)?;
            return Err(e.into());
        }
    } else {
        self_replace::self_replace(&new)?;
    }
    Ok(())
}
fn update() -> Result<()> {
    ui::note(format!(
        "git-switch {VERSION}  ·  https://github.com/{REPO}/releases"
    ));
    let http = client()?;
    let Some(data) = latest(&http)? else {
        ui::note(t("no_release"));
        return Ok(());
    };
    let Some(info) = release(&data)? else {
        ui::success(t("up_to_date"));
        return Ok(());
    };
    let manager = installation()?;
    consent(&tr!("install_version", info.version), false)?;
    let response = http
        .get(&info.url)
        .send()
        .map_err(|_| anyhow!("{}", t("network_error")))?;
    ensure!(response.status().is_success(), "{}", t("bad_release"));
    let mut bytes = vec![];
    response.take(LIMIT + 1).read_to_end(&mut bytes)?;
    replace(manager, &bytes, &info)?;
    ui::success(t("updated"));
    Ok(())
}

pub fn run(args: &[String]) -> Result<()> {
    match args {
        [] => loop {
            let title = format!("{}  ·  git-switch v{VERSION}", t("settings"));
            if !menu::interactive() {
                ui::output(format_args!(
                    "git-switch {VERSION} (Rust)  ·  {}",
                    t("settings")
                ))?;
            }
            let options = [
                t("language").into(),
                t("update").into(),
                t("uninstall").into(),
            ];
            let done = match menu::choose(&title, &options, 0)? {
                1 => language(None)?,
                2 => match update() {
                    Err(err) if err.is::<crate::input::Back>() => false,
                    result => {
                        result?;
                        true
                    }
                },
                3 => uninstall()?,
                _ => true,
            };
            if done {
                break;
            }
        },
        [action] if action == "language" => {
            language(None)?;
        }
        [action, code] if action == "language" => {
            language(Some(code))?;
        }
        [action] if action == "update" => update()?,
        [action] if action == "uninstall" => {
            uninstall()?;
        }
        _ => bail!("{}", t("bad_args")),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_release_only_and_strict_digests() {
        let name = asset();
        let url = format!("https://github.com/{REPO}/releases/download/v99.0.0/{name}");
        let data = json!({"tag_name":"v99.0.0","assets":[{"name":name,"browser_download_url":url,"digest":format!("sha256:{:x}",Sha256::digest(b"native"))}]});
        let info = release(&data).unwrap().unwrap();
        assert!(verify(b"native", &info).is_ok());
        assert!(verify(b"modified", &info).is_err());
        for (field, value) in [
            ("browser_download_url", "https://example.invalid/test"),
            ("name", "other"),
            ("digest", "sha256:"),
        ] {
            let mut v = data.clone();
            v["assets"][0][field] = json!(value);
            assert!(release(&v).is_err());
        }
        assert!(release(&json!({"tag_name":"v1.0.0"})).unwrap().is_none());
        assert!(release(&json!({"tag_name":"v99.0.1","prerelease":true})).is_err());
    }
}
