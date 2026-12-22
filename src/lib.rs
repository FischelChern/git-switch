use anyhow::{ensure, Result};
use i18n::t;
use std::{
    env,
    io::{self, Write},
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
mod menu;
mod profile;
mod projects;
mod remote;
mod settings;

fn line(prompt: &str) -> Result<String> {
    print!("{prompt} > ");
    io::stdout().flush()?;
    let mut value = String::new();
    ensure!(io::stdin().read_line(&mut value)? > 0, "{}", t("cancelled"));
    Ok(value.trim().to_string())
}

fn ask(prompt: &str, default: Option<&str>) -> Result<String> {
    let mut value = match default {
        Some(d) => line(&format!("{prompt} [{d}]"))?,
        None => line(prompt)?,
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
            if err.to_string() == t("cancelled") {
                eprintln!("{}", t("cancelled"));
                130
            } else {
                eprintln!("{}", tr!("failure", err));
                1
            }
        }
    }
}
