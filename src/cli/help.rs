use crate::{
    i18n::{t, LANGUAGES},
    profile::{MODES, PLATFORMS},
    ui::{self, Tone},
    VERSION,
};

const COMMANDS: &[(&str, &str, &str)] = &[
    ("gits", "select_id", "accounts"),
    ("gits add / -a", "add", "accounts"),
    ("gits list / -l [ID]", "list", "accounts"),
    ("gits get / -g", "get", "accounts"),
    ("gits 2 [--remote upstream]", "switch", "bindings"),
    ("gits -g 3", "global", "bindings"),
    ("gits 2 clone / -c <URL> [DIR]", "clone", "repositories"),
    ("gits 4 repo list / -r / -r -l", "repo_list", "repositories"),
    (
        "gits 4 repo clone 1 / -r -c 1",
        "clone_index",
        "repositories",
    ),
    ("gits 4 -r --ask-token", "api_once", "repositories"),
    ("gits 4 -r --use-git-token", "api_use_git", "repositories"),
    ("gits update 2 / -u 2", "edit", "accounts"),
    ("gits del / -d [ID]", "delete", "accounts"),
    ("gits [-g] current", "binding", "bindings"),
    ("gits [-g] reset", "reset", "bindings"),
    ("gits setting / -s", "settings", "settings"),
    ("gits -s language [CODE]", "language", "settings"),
    ("gits -s update", "update", "settings"),
    ("gits -s uninstall", "uninstall", "settings"),
    ("gits -v / --version", "version", "settings"),
];

fn grouped() {
    let cols = ui::size().0.min(96);
    let left = COMMANDS.iter().map(|(cmd, _, _)| cmd.len()).max().unwrap() + 4;
    println!(
        "{}",
        ui::heading(
            &format!("git-switch  v{VERSION}"),
            "gits  ·  -h / --help / help",
            cols
        )
    );
    for group in ["accounts", "bindings", "repositories", "settings"] {
        println!("\n{}", ui::heading(t(group), "", cols));
        for &(cmd, label, _) in COMMANDS.iter().filter(|entry| entry.2 == group) {
            if cols < left + 24 {
                for part in ui::wrap(cmd, cols.saturating_sub(2)) {
                    println!("  {}", Tone::Strong.paint(part));
                }
                for part in ui::wrap(t(label), cols.saturating_sub(4)) {
                    println!("    {}", Tone::Muted.paint(part));
                }
            } else {
                let (name, aliases) = cmd
                    .split_once(" / ")
                    .map_or((cmd, ""), |(name, _)| (name, &cmd[name.len()..]));
                let padding = " ".repeat(left - cmd.len() - 2);
                let mut prefix = format!(
                    "  {}{}{padding}",
                    Tone::Strong.paint(name),
                    Tone::Muted.paint(aliases)
                );
                for part in ui::wrap(t(label), cols - left) {
                    println!("{prefix}{part}");
                    prefix = " ".repeat(left);
                }
            }
        }
    }
    println!();
    ui::note(format!("gits -l  ·  {}", t("account_keys")));
    ui::caution(t("help_note"));
}

pub(super) fn show(action: &str) -> std::io::Result<()> {
    if ui::tty() {
        grouped();
    } else {
        ui::output(format_args!(
            "git-switch {VERSION} (Rust)  ·  gits  ·  -h / --help / help"
        ))?;
        for &(cmd, label, _) in COMMANDS {
            ui::output(format_args!("  {cmd:<33} {}", t(label)))?;
        }
        ui::output(format_args!("\ngits -l  ·  {}", t("account_keys")))?;
        ui::output(t("help_note"))?;
    }

    let mut options = vec![];
    if matches!(action, "add" | "update" | "-a" | "-u") {
        options.push(t("defaults").to_owned());
        options.push("--name  --email  --account  --note  --host  --org  --login (update)".into());
        options.push(format!(
            "--mode {}  --key  --ssh-user",
            MODES.map(|m| m.0).join("|")
        ));
        options.push("--mode existing  (github, gitee, gitea)".into());
        options.push("Gitee OAuth  ·  gits add --provider gitee --mode browser".into());
        options.push(format!("--provider {}", PLATFORMS.map(|p| p.0).join("|")));
    }
    if matches!(action, "-s" | "setting" | "settings") {
        options.push(format!("CODE  {}", LANGUAGES.map(|l| l.0).join("  ")));
    }
    if ui::tty() && !options.is_empty() {
        println!("\n{}", ui::section(t("options")));
    }
    for option in options {
        ui::note(option);
    }
    Ok(())
}
