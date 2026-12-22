# git-switch

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [Français](README.fr.md) · [Español](README.es.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md)

Switch Git accounts per repository, keep a global default and clone by number. Both commands use the same profiles. Git’s own `git switch` still changes branches.

## Install and update

The CLI is written in Rust. Install Git and, for SSH, OpenSSH. With Node.js 18+ and npm, the command below installs both `git-switch` and `gits`. It downloads the latest stable binary from GitHub Releases for macOS, Linux or Windows (x64 and arm64). If needed, it adds npm’s global command directory to your user PATH. Open a new terminal after a PATH change. Run `gits -s update` to upgrade the binary or repeat the install command to refresh the npm launcher too.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
git-switch --version
```

Before the first release, or to build from source, install stable Rust and run the following in a checkout. Choose one installation method.

```sh
cargo install --path . --locked
```

## Quick start

The CLI starts in Simplified Chinese. Choose your language once. All help forms use that preference. Add an account anywhere, then enter a Git repository and select its number. The examples use account 1.

Use ↑/↓ and Enter or type an option number. Select the platform and, where offered, hosted or self-hosted. Only a custom server needs an address. Browser login starts before the commit prompts. Confirm the suggested author name and email, or enter a missing email. Esc cancels authorization. It times out after five minutes.

```sh
gits -s language en
gits -h
gits -a
gits -l
gits 1
gits current
```

## Commands

| Commands | Shortcut / scope | Action |
| --- | --- | --- |
| `gits add` | `gits -a` | Add credentials |
| `gits list` | `gits -l` | List accounts |
| `gits update 2` | `gits -u 2` | Edit account or credentials |
| `gits del 2` | `gits -d 2` | Delete account and managed credentials |
| `gits 1` | `git-switch 1` | Switch this repository's account |
| `gits --global 1` | `gits -g 1` | Global default |
| `gits 1 repo list` | `gits 1 -r / gits 1 -r -l` | List owned and shared repositories |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | Clone by number from the last list |
| `gits 1 clone URL` | `gits 1 -c URL` | Clone and bind the selected account |
| `gits 1 -r --ask-token` | — | Prompt for an API token for this list only, without saving it |
| `gits current` | `gits -g current` | Current binding |
| `gits reset` | `gits -g reset` | Restore previous configuration |
| `gits setting` | `gits -s` | Settings |
| `gits --version` | `gits -v` | Show version |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

Repository numbers belong to one account’s last successful list. Refreshing may change them. Your own and shared repositories appear together, including accessible private and organization repositories. SSH profiles need a separate API token to list repositories. A one-time token is never saved.

```sh
gits 1 -r
gits 1 -r -c 2
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

## Authentication and scope

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

Browser login uses [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) with GitHub, GitLab, Bitbucket and Azure DevOps. Self-hosted services may require OAuth setup. For a password or token, install GCM and enable the system credential store. Linux needs Secret Service. SSH uses an existing private key path. The existing-credentials mode uses your configured Git helper.

Local bindings override global defaults. Worktrees share repository settings. Review URL changes before confirming. HTTP sends credentials in clear text. Prefer HTTPS. After editing an account, select it again in each affected repository.

## Settings and removal

`gits -s` · ↑↓ Move  Enter Select  Number Pick  Esc / 0 Back

```sh
gits -s
gits -s update
gits -s uninstall
```

The update menu checks stable [GitHub Releases](https://github.com/FischelChern/git-switch/releases). It verifies the installer’s SHA-256 digest, package name and version. If no release exists, update from source instead. The uninstall menu can keep accounts or delete local profiles and managed credentials. It leaves external credentials, SSH keys and Git configuration intact. To undo bindings first, run `gits reset` inside each affected repository. If you set a global default, also run `gits -g reset` once. To remove just the npm installation, run

```sh
npm uninstall -g @fischelchern/git-switch
```

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
npm test
npm pack --ignore-scripts
```

[Apache-2.0](LICENSE)
