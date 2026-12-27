<div align="center">

# 🔀 git-switch

Choose the commit name, email and sign-in for each repository. Set a global default or clone by number. `git-switch` and `gits` share the same profiles. Git’s own `git switch` still changes branches.

[![GitHub Release](https://img.shields.io/github/v/release/FischelChern/git-switch?logo=github&color=2563eb)](https://github.com/FischelChern/git-switch/releases/latest) [![npm](https://img.shields.io/npm/v/@fischelchern/git-switch?logo=npm&color=cb3837)](https://www.npmjs.com/package/@fischelchern/git-switch) [![Rust](https://img.shields.io/badge/Rust-stable-73452d?logo=rust)](https://www.rust-lang.org/) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-16704a)](https://github.com/FischelChern/git-switch/blob/main/LICENSE)

[**🚀 Releases**](https://github.com/FischelChern/git-switch/releases) · [**npm**](https://www.npmjs.com/package/@fischelchern/git-switch) · [**SHA256SUMS**](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS)

[English](https://github.com/FischelChern/git-switch/blob/main/README.md) · [简体中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-CN.md) · [繁體中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-TW.md) · [Français](https://github.com/FischelChern/git-switch/blob/main/docs/README.fr.md) · [Español](https://github.com/FischelChern/git-switch/blob/main/docs/README.es.md) · [हिन्दी](https://github.com/FischelChern/git-switch/blob/main/docs/README.hi.md) · [العربية](https://github.com/FischelChern/git-switch/blob/main/docs/README.ar.md) · [বাংলা](https://github.com/FischelChern/git-switch/blob/main/docs/README.bn.md) · [Português](https://github.com/FischelChern/git-switch/blob/main/docs/README.pt.md) · [Bahasa Indonesia](https://github.com/FischelChern/git-switch/blob/main/docs/README.id.md)

</div>

[📥 Install](#install) · [🚀 Quick start](#quickstart) · [⌨️ Commands](#commands) · [👤 Accounts](#accounts) · [📚 Repositories](#repositories) · [🔐 Authentication](#authentication) · [⚙️ Settings](#settings) · [🛠️ Development](#development)

> [!NOTE]
> In [v1.2.0](https://github.com/FischelChern/git-switch/releases/tag/v1.2.0), sign in to Gitee.com in the browser or reuse Git credentials for GitHub, Gitee and Gitea. Use `--ask-token` for a single repository query without saving the token.

<a name="install"></a>

## 📥 Install and update

**macOS, Windows and Linux · x64 and ARM64**

Install Git first. Choose one installation method. The npm launcher requires Node.js 18+ and downloads the latest stable native binary, checking its SHA-256 digest and version. It adds the global npm command directory to your user PATH if needed. Open a new terminal after a PATH change.

### 📦 [npm](https://www.npmjs.com/package/@fischelchern/git-switch)

```sh
npm install -g @fischelchern/git-switch
git-switch --version
gits -v
```

| Update | Uninstall |
| --- | --- |
| `npm update -g @fischelchern/git-switch` · `npm install -g @fischelchern/git-switch@latest` | `npm uninstall -g @fischelchern/git-switch` |

Keep the `@fischelchern/` prefix when installing. Use either `git-switch` or `gits` after installation. Run `gits -s update` to update only the native program. If your npm setup blocks install scripts, allow this package’s `postinstall` and run `npm rebuild -g @fischelchern/git-switch`.

Bash loads the npm directory for both login and interactive shells. An older installation earlier on PATH still takes priority. If the version looks wrong, check `type -a gits git-switch` in Bash or Zsh, or `Get-Command gits, git-switch -All` in PowerShell.

> [!TIP]
> With [Node.js 22.21+ on the 22.x line or 24+](https://nodejs.org/en/learn/http/enterprise-network-configuration), the installer automatically uses `HTTPS_PROXY` and respects `NO_PROXY`. Set `NODE_USE_ENV_PROXY=0` to disable automatic proxy use. Older versions use a direct connection. To allow this package’s install script once in npm 11.21, add [`--allow-scripts=@fischelchern/git-switch`](https://docs.npmjs.com/cli/v11/commands/npm-install/#allow-scripts).
>
> The installer makes up to three attempts for temporary download errors. If the final message mentions release metadata or the binary, check your connection and proxy settings before retrying. A failed checksum or version check stops installation immediately.

<details>
<summary>Try without npm registry access</summary>

For the launcher from the main branch, use this archive. It still fetches a stable binary from Releases.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
```

</details>

### 💾 [Direct downloads · Releases](https://github.com/FischelChern/git-switch/releases/latest)

| OS | x64 | ARM64 |
| --- | --- | --- |
| macOS | [macOS x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-x86_64) | [macOS ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-aarch64) |
| Linux | [Linux x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-x86_64) | [Linux ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-aarch64) |
| Windows | [Windows x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-x86_64.exe) | [Windows ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-aarch64.exe) |

Check the file against [`SHA256SUMS`](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS). Rename it to `git-switch` (`git-switch.exe` on Windows), make it executable on macOS or Linux, and put it in a directory on PATH. Copy it as `gits` or `gits.exe` for the short command. To update or uninstall a manual copy, replace or remove both files yourself.

### 🦀 Build from source

With stable Rust and Cargo, run this from a checkout. Both commands are installed.

```sh
cargo install --path . --locked
```

<a name="quickstart"></a>

## 🚀 Quick start

The CLI starts in Simplified Chinese. Choose your language once. All help forms use that preference. Add an account anywhere, then enter a Git repository and select its number. The examples use account 1.

```sh
gits -s language en
gits -h
gits -a
gits -l
```

### Example account list

```text
ID  Git platform  Name       Account    Note
1   GitHub        Alex Chen  alex-dev   Personal
2   GitLab        Alex Chen  alex-work  Work
```

`↑↓ or number  Enter Details  U Edit  D Delete  Esc Back`

### In an existing repository

Use the current profile number. This example selects account 1 for the current repository and shows the resulting identity.

```sh
gits 1
gits current
```

Use `gits 1 --remote upstream` to choose a named remote. `gits -g 1` sets the global default without changing remote URLs. `gits reset` restores the previous local configuration, and `gits -g reset` restores the global one.

<a name="commands"></a>

## ⌨️ Commands

| Commands | Shortcut / scope | Action |
| --- | --- | --- |
| `gits` | `git-switch` | Choose a profile in the terminal |
| `gits add` | `gits -a` | Add credentials |
| `gits list` | `gits -l` | List accounts |
| `gits list 1` | `gits -l 1` | Git account details |
| `gits get` | `gits -g` | Import recognized Git identities on this computer |
| `gits update 2` | `gits -u 2` | Edit account or credentials |
| `gits del` / `gits del 2` | `gits -d` / `gits -d 2` | Delete account and managed credentials |
| `gits 1` | `git-switch 1` | Switch this repository's account |
| `gits --global 1` | `gits -g 1` | Global default |
| `gits 1 repo list` | `gits 1 -r` / `gits 1 -r -l` | List owned and shared repositories |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | Clone by number from the last list |
| `gits 1 clone URL` | `gits 1 -c URL` | Clone and bind the selected account |
| `gits 1 -r --ask-token` | — | Prompt for an API token for this list only, without saving it |
| `gits 1 -r --use-git-token` | — | Confirm the saved Git credential is a token and use it once without saving a copy |
| `gits current` | `gits -g current` | Current binding |
| `gits reset` | `gits -g reset` | Restore previous configuration |
| `gits setting` | `gits -s` | Settings |
| `gits --version` | `gits -v` | Show version |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

<a name="accounts"></a>

## 👤 Accounts

### `gits -l`

In `gits -l`, use ↑↓ or type an account number. Press `Enter` for details, `U` to edit, or `Esc` to go back. The same account stays selected after editing. When adding or editing an account, `Esc` goes back one step and `Ctrl+C` quits the wizard. If you leave a password or token field, enter the secret again when you return.

`U` and `D` work only in the account list. Press `D` to review what will be removed. Type `y` and press Enter to delete. Press Enter without typing, `N`, or `Esc` to keep the account.

> [!IMPORTANT]
> After you delete an account, the list is renumbered from 1 with no gaps. All commands use the current numbers in `gits -l`. Existing repository bindings stay intact. A hard-coded number in a script may point to a different account.

Profile edits and deletion do not rewrite existing repositories. Reapply the profile to pick up changes. A deleted profile’s existing binding shows `—` in `gits current`.

### `gits get` · `gits -g`

`gits get` or `gits -g` scans accessible projects under your home directory and the extra roots below. It imports Git identities into `gits list` and preserves existing notes. It skips hidden directories, caches, dependency folders and the tool itself. No passwords, tokens or key contents are imported. A commit email is not proof of a login. Use `gits -u ID` to complete unconfirmed entries before switching. `gits -g 3` still sets account 3 as the global default.

In `gits -l`, select an account to see its details or use `gits -l 1` directly. The local list shows names, paths and whether each project uses a local binding or the global default. It checks `~/WorkSpace`, the current repository and previously selected projects. Set `GIT_SWITCH_SCAN_ROOTS` to add folders. Repository discovery is read-only.

<a name="repositories"></a>

## 📚 Repositories

Repository numbers belong to one account’s last successful list. Refreshing may change them. Your own and shared repositories appear together, including accessible private and organization repositories.

For password and SSH profiles, `gits 1 -r` prompts privately for an API token with repository read access. After a successful query, Git Credential Manager saves it for this profile separately from the Git password or SSH key. The next query reuses it. If the server rejects the saved token, enter a replacement or press `Esc` to go back. For Gitblit, the RPC API uses the account password with HTTP Basic authentication.

Token and browser profiles reuse their sign-in credentials. `gits 1 -r --ask-token` always uses a temporary token for one query, leaving saved credentials unchanged. When supplying a Gitee token manually, use a [personal access token](https://gitee.com/profile/personal_access_tokens) from the same account.

For an existing Git credential or an older combined profile, answer `y` only if the saved credential is a personal access token. `gits 1 -r` checks the platform login and saves a separate API copy only after all pages succeed. Answer `n` to supply a different token. `gits 1 -r --use-git-token` confirms reuse for one query without saving a copy. Never use this flag for a password.

GitHub fine-grained tokens need Metadata read access to the selected repositories and Contents read access to clone private repositories. On Gitee, grant account and repository read access and use a token for HTTPS with two-factor authentication. Gitea needs `read:user` and `read:repository`. Optional `read:organization` helps distinguish organizations from collaborators. Lists reflect the token’s access.

```sh
gits 1 -r
```

| ID | Ownership | Visibility | Repository |
| --- | --- | --- | --- |
| 1 | Personal | Public | dotfiles |
| 2 | Organization/team | Private | studio/api |
| 3 | Collaborator | Private | mobile |
| 4 | Personal | Private | notes |

After the list loads, press Enter for repository details. Cloning requires confirmation. The columns show ownership and visibility separately. A custom Git service supports cloning by URL, but not repository discovery.

### Examples

**`alex-dev` → `studio/api`**

```sh
gits 1 -r -c 2
```

**HTTPS**

```sh
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

**SSH**

```sh
gits 1 -c git@github.com:FischelChern/git-switch.git git-switch-ssh
```

<a name="authentication"></a>

## 🔐 Authentication and scope

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

1. **Account password** · `--mode password`
2. **SSH private key** · `--mode ssh`
3. **Token** · `--mode token`
4. **Browser sign-in** · `--mode browser`

GitHub, Gitee and Gitea support `--mode existing` to keep using your Git credential helper. On GitHub.com it replaces password at option 1 and token (3) is the default. On Gitee and Gitea it is option 5.

Only use a password if your server supports it. Older combined password/token entries default to password. To use a token for both Git and the API, run `gits -u 1 --mode token --login`.

Select the platform and, where offered, hosted or self-hosted. Only a custom server needs an address. Browser login starts before the commit prompts. Confirm the suggested author name and email, or enter a missing email. Esc cancels authorization. It times out after five minutes.

Browser login uses [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) with GitHub, GitLab, Bitbucket and Azure DevOps. Self-hosted services may require OAuth setup. For a password or token, install GCM and enable the system credential store. Linux needs Secret Service. OpenSSH uses an existing private key path.

**Gitee.com** supports native browser sign-in with `gits add --provider gitee --mode browser`. Confirm the account in the browser, then return to the terminal. Use `gits 1 -r` to list repositories or `gits -u1 --login` to sign in again, replacing `1` with your profile number. GCM stores the credentials. No personal token or Git OAuth settings are required.

The [git-switch authorization service](https://github.com/FischelChern/git-switch/blob/main/services/gitee-oauth/README.md) exchanges the authorization code for tokens and passes them to the CLI. It requests `user_info` and `projects`. Gitee groups project viewing, creation and updates under `projects`. Listing repositories only reads data.

Choose hosted or self-hosted after selecting a platform. For a self-hosted service, enter the URL before choosing authentication. A URL can include a web port and context path, such as `https://git.example.org:8443/git`. For a nonstandard SSH port use `ssh://git.example.org:2222`. Other hosts require a compatible server and configured [GCM generic OAuth](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) for browser login. Missing OAuth settings stop the flow.

Local bindings override global defaults. Worktrees share repository settings. Review URL changes before confirming. HTTP can expose credentials in clear text. Prefer HTTPS. After editing an account, select it again in each affected repository.

> [!TIP]
> Use `--org` for an Azure DevOps organization, `--api-port` for a custom SSH profile’s web API port, and `gits -u 1 --login` to authenticate again. Keep passwords and tokens out of commands and URLs.
>
> `gits 1 -r --api-port 8443` changes only the web port for that query. It preserves the scheme and deployment path, and keeps API tokens separate for each endpoint.

<a name="settings"></a>

## ⚙️ Settings and removal

`gits -s` · ↑↓ or number  Enter Confirm  ⌫ / Del Edit  Esc Back

| # | Settings | Commands |
| --- | --- | --- |
| 1 | Language | `gits -s language` · `gits -s language en` |
| 2 | Check for updates | `gits -s update` |
| 3 | Uninstall | `gits -s uninstall` |

Run `gits -s` to choose a language, update or uninstall. An npm or Cargo installation can check [GitHub Releases](https://github.com/FischelChern/git-switch/releases) and verify the binary before updating. Uninstall can keep your profiles or delete them along with managed credentials, local lists and preferences. External Git credentials, SSH key files and Git configuration stay in place. Reset any bindings you want to remove first.

<a name="development"></a>

## 🛠️ Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
cargo run --release --locked --bin gits -- add -h
npm test
npm pack --ignore-scripts
```

⚖️ [Apache-2.0](https://github.com/FischelChern/git-switch/blob/main/LICENSE)
