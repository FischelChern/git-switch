use anyhow::{ensure, Result};
use i18n::t;
use std::{
    env,
    io::{self, IsTerminal, Write},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

macro_rules! tr {
    ($key:expr, $($value:expr),+ $(,)?) => {
        crate::i18n::format_message(crate::i18n::t($key), &[$($value.to_string()),+])
    };
}

mod auth;
mod catalog;
mod cli;
mod git;
mod i18n;
mod input;
mod menu;
mod profile;
mod projects;
mod remote;
mod settings;
mod ui;

fn line(prompt: &str) -> Result<String> {
    if io::stdin().is_terminal() {
        return Ok(input::read(prompt, false)?.trim().to_owned());
    }
    write!(io::stdout(), "{prompt} > ")?;
    io::stdout().flush()?;
    let mut value = String::new();
    ensure!(io::stdin().read_line(&mut value)? > 0, "{}", t("cancelled"));
    Ok(value.trim().to_string())
}

fn ask(prompt: &str, default: Option<&str>) -> Result<String> {
    let mut value = match default {
        Some(d) if !d.is_empty() => line(&format!("{prompt} [{d}]"))?,
        _ => line(prompt)?,
    };
    if value.is_empty() {
        value = default
            .ok_or_else(|| anyhow::anyhow!("{}", t("required")))?
            .into();
    }
    Ok(value)
}

fn yes(prompt: &str) -> Result<bool> {
    Ok(matches!(
        line(&format!("{prompt} [y/N]"))?.to_lowercase().as_str(),
        "y" | "yes" | "是" | "oui" | "sí" | "sim" | "ya" | "نعم" | "हाँ" | "হ্যাঁ"
    ))
}

fn consent(prompt: &str, skip: bool) -> Result<()> {
    ensure!(
        skip || yes(&format!("{} {}", prompt, t("continue")))?,
        "{}",
        t("cancelled")
    );
    Ok(())
}

pub fn main() -> i32 {
    match cli::run(env::args().skip(1).collect()) {
        Ok(()) => 0,
        Err(err) => {
            if err.is::<input::Back>() {
                0
            } else if err.to_string() == t("cancelled") {
                ui::warning(t("cancelled"));
                130
            } else {
                ui::failure(tr!("failure", err));
                1
            }
        }
    }
}
