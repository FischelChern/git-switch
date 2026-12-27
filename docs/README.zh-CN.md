<div align="center">

# 🔀 git-switch

为每个仓库单独设置提交姓名、邮箱和拉取推送账号，也能设置全局默认账号或按编号克隆。`git-switch` 和 `gits` 共用账号，Git 原有的 `git switch` 仍用于切换分支。

[![GitHub Release](https://img.shields.io/github/v/release/FischelChern/git-switch?logo=github&color=2563eb)](https://github.com/FischelChern/git-switch/releases/latest) [![npm](https://img.shields.io/npm/v/@fischelchern/git-switch?logo=npm&color=cb3837)](https://www.npmjs.com/package/@fischelchern/git-switch) [![Rust](https://img.shields.io/badge/Rust-stable-73452d?logo=rust)](https://www.rust-lang.org/) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-16704a)](https://github.com/FischelChern/git-switch/blob/main/LICENSE)

[**🚀 Releases**](https://github.com/FischelChern/git-switch/releases) · [**npm**](https://www.npmjs.com/package/@fischelchern/git-switch) · [**SHA256SUMS**](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS)

[English](https://github.com/FischelChern/git-switch/blob/main/README.md) · [简体中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-CN.md) · [繁體中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-TW.md) · [Français](https://github.com/FischelChern/git-switch/blob/main/docs/README.fr.md) · [Español](https://github.com/FischelChern/git-switch/blob/main/docs/README.es.md) · [हिन्दी](https://github.com/FischelChern/git-switch/blob/main/docs/README.hi.md) · [العربية](https://github.com/FischelChern/git-switch/blob/main/docs/README.ar.md) · [বাংলা](https://github.com/FischelChern/git-switch/blob/main/docs/README.bn.md) · [Português](https://github.com/FischelChern/git-switch/blob/main/docs/README.pt.md) · [Bahasa Indonesia](https://github.com/FischelChern/git-switch/blob/main/docs/README.id.md)

</div>

[📥 安装](#install) · [🚀 快速上手](#quickstart) · [⌨️ 命令速查](#commands) · [👤 账号管理](#accounts) · [📚 仓库与克隆](#repositories) · [🔐 认证](#authentication) · [⚙️ 设置](#settings) · [🛠️ 开发](#development)

> [!NOTE]
> [v1.2.0](https://github.com/FischelChern/git-switch/releases/tag/v1.2.0) 支持 Gitee.com 网页授权，也能在 GitHub、Gitee 和 Gitea 复用已有 Git 凭证。只想临时查询一次仓库，可加 `--ask-token`，令牌不会保存。

<a name="install"></a>

## 📥 安装与更新

**macOS、Windows 和 Linux · x64 与 ARM64**

先安装 Git，再任选一种方式安装。npm 需要 Node.js 18 及以上版本。安装脚本从 GitHub Releases 下载最新正式版程序，核对 SHA-256 和版本号。若用户 PATH 缺少 npm 全局命令目录，脚本会自动补齐，重新打开终端后生效。

### 📦 [npm](https://www.npmjs.com/package/@fischelchern/git-switch)

```sh
npm install -g @fischelchern/git-switch
git-switch --version
gits -v
```

| 更新 | 卸载 |
| --- | --- |
| `npm update -g @fischelchern/git-switch` · `npm install -g @fischelchern/git-switch@latest` | `npm uninstall -g @fischelchern/git-switch` |

包名中需保留 `@fischelchern/`。安装后可用 `git-switch` 或 `gits`。只更新原生程序可运行 `gits -s update`。若 npm 阻止安装脚本，请允许本包的 `postinstall`，再执行 `npm rebuild -g @fischelchern/git-switch`。

Bash 的登录终端和交互终端都会加载 npm 命令目录。若 PATH 中排在前面的目录有旧版，终端仍会优先使用旧版。版本不符时，在 Bash 或 Zsh 运行 `type -a gits git-switch`，在 PowerShell 运行 `Get-Command gits, git-switch -All`，查看命令的实际路径。

> [!TIP]
> [Node.js 22 系列的 22.21 及以上版本、24 及以上版本](https://nodejs.org/en/learn/http/enterprise-network-configuration)会在安装时沿用 `HTTPS_PROXY` 和 `NO_PROXY`。设置 `NODE_USE_ENV_PROXY=0` 可关闭自动代理。旧版 Node.js 保持直连。npm 11.21 若提示安装脚本未授权，可给安装命令加上 [`--allow-scripts=@fischelchern/git-switch`](https://docs.npmjs.com/cli/v11/commands/npm-install/#allow-scripts)，仅本次允许该包执行脚本。
>
> 遇到临时网络故障，安装器最多尝试三次。若提示版本信息或原生程序下载失败，请检查网络和代理设置后再安装。校验值或版本不匹配时，安装会立即停止。

<details>
<summary>通过 GitHub 源码包安装</summary>

也可直接从主分支安装 npm 启动器，原生程序仍从正式 Release 下载。

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
```

</details>

### 💾 [直接下载 · Releases](https://github.com/FischelChern/git-switch/releases/latest)

| OS | x64 | ARM64 |
| --- | --- | --- |
| macOS | [macOS x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-x86_64) | [macOS ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-aarch64) |
| Linux | [Linux x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-x86_64) | [Linux ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-aarch64) |
| Windows | [Windows x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-x86_64.exe) | [Windows ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-aarch64.exe) |

用 [`SHA256SUMS`](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS) 核对文件。下载后改名为 `git-switch`，Windows 使用 `git-switch.exe`。macOS 和 Linux 需添加可执行权限。将文件放在 PATH 内的目录，再复制一份命名为 `gits` 或 `gits.exe` 即可使用短命令。手动安装的两个文件需自行替换或删除。

### 🦀 从源码构建

安装稳定版 Rust 和 Cargo 后，在源码根目录执行以下命令，同时安装两个入口。

```sh
cargo install --path . --locked
```

<a name="quickstart"></a>

## 🚀 快速上手

命令行默认简体中文，选择的语言会保存，所有帮助入口都会跟随。可以在任意目录添加账号，然后进入 Git 仓库选择编号。示例使用 1 号账号。例如，`gits -s language en` 切到英文，`gits -s language zh-CN` 切回简体中文。

```sh
gits -s language zh-CN
gits -h
gits -a
gits -l
```

### 账号列表示例

```text
编号  Git 平台  用户名     账号       备注
1     GitHub    Alex Chen  alex-dev   个人
2     GitLab    Alex Chen  alex-work  工作
```

`↑↓ 或数字选择  回车 详情  U 修改  D 删除  Esc 返回`

### 进入已有项目后

按当前列表编号选择。下面的示例给当前仓库应用 1 号账号，并查看实际身份。

```sh
gits 1
gits current
```

多个远程可用 `gits 1 --remote upstream` 指定目标。`gits -g 1` 设置全局默认账号并保留原远程地址。`gits reset` 恢复当前仓库的原配置，`gits -g reset` 恢复全局原配置。

<a name="commands"></a>

## ⌨️ 命令速查

| 命令速查 | 简写 / 范围 | 用途 |
| --- | --- | --- |
| `gits` | `git-switch` | 在终端选择要应用的账号 |
| `gits add` | `gits -a` | 添加凭证 |
| `gits list` | `gits -l` | 查看账号列表 |
| `gits list 1` | `gits -l 1` | Git 账号详情 |
| `gits get` | `gits -g` | 扫描本机项目，自动导入可识别的 Git 身份 |
| `gits update 2` | `gits -u 2` | 修改账号或凭证 |
| `gits del` / `gits del 2` | `gits -d` / `gits -d 2` | 删除账号和托管凭证 |
| `gits 1` | `git-switch 1` | 切换当前仓库账号 |
| `gits --global 1` | `gits -g 1` | 全局默认 |
| `gits 1 repo list` | `gits 1 -r` / `gits 1 -r -l` | 列出所有拥有和参与的仓库 |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | 按上次列表的编号克隆 |
| `gits 1 clone URL` | `gits 1 -c URL` | 用指定账号克隆并绑定 |
| `gits 1 -r --ask-token` | — | 仅本次查询仓库时输入 API Token，不保存 |
| `gits 1 -r --use-git-token` | — | 确认已有 Git 凭证是令牌，仅本次用于 API，不另存 |
| `gits current` | `gits -g current` | 当前绑定 |
| `gits reset` | `gits -g reset` | 恢复绑定前的配置 |
| `gits setting` | `gits -s` | 设置 |
| `gits --version` | `gits -v` | 显示版本 |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

<a name="accounts"></a>

## 👤 账号管理

### `gits -l`

在 `gits -l` 用 ↑↓ 或输入编号选择账号。按 `Enter` 查看详情，按 `U` 修改，按 `Esc` 返回。修改后仍选中原账号。添加或修改时，`Esc` 返回上一步，`Ctrl+C` 退出整个操作。密码或 Token 退回后需重新输入。

`U` 和 `D` 只在账号列表生效。按 `D` 后核对账号和删除范围，输入 `y` 再按回车才能删除。直接回车、`N` 或 `Esc` 都会保留账号。

> [!IMPORTANT]
> 删除后账号编号从 1 开始连续排列。所有数字命令都以最新的 `gits -l` 为准，已有仓库绑定保持不变。脚本里写死的编号可能指向其他账号。

修改或删除账号不会批量改写仓库。修改后在项目里重新选择即可生效。已删除账号的旧绑定在 `gits current` 中显示为 `—`。

### `gits get` · `gits -g`

`gits get` 或不带编号的 `gits -g` 会扫描当前用户主目录和附加目录，自动将可识别的 Git 身份去重导入 `gits list`，保留已有备注。跳过隐藏目录、系统缓存、依赖和工具自身。只导入身份信息，不读取或复制密码、Token、私钥内容。仅有提交邮箱时无法确定平台登录名，请用 `gits -u 编号` 补全「待确认」记录后再切换。`gits -g 3` 仍设置 3 号为全局默认。

在 `gits -l` 选择账号，或用 `gits -l 1` 直接查看详情。本地仓库按名称、路径和账号来源展示，区分项目绑定与全局默认，不会跳转目录。只读扫描 `~/WorkSpace`、当前仓库和曾经切换或克隆的项目。可用 `GIT_SWITCH_SCAN_ROOTS` 添加根目录，macOS 和 Linux 用冒号分隔，Windows 用分号分隔。扫描跳过 Git 内部目录、工具自身、符号链接和常见依赖及构建目录。

<a name="repositories"></a>

## 📚 仓库与克隆

仓库编号属于该账号最近一次成功的查询结果，刷新后可能变化。列表合并个人、协作和组织仓库，包含有权访问的私有项目。

使用账号密码或 SSH 时，首次执行 `gits 1 -r` 会单独提示输入有仓库读取权限的 API 令牌，输入时不回显。查询成功后，Git Credential Manager 会把令牌按账号保存到系统凭证库，与 Git 密码和 SSH 私钥分开。下次查询自动复用。已保存的令牌被拒绝时，可输入新令牌或按 `Esc` 返回。Gitblit 的 RPC 接口使用账号密码进行 HTTP Basic 认证。

令牌和浏览器授权模式直接复用登录凭证。`gits 1 -r --ask-token` 只在本次查询使用临时令牌，不覆盖已保存的凭证。只有手动提供 Gitee 令牌时，才需要填写同一账号的[私人令牌](https://gitee.com/profile/personal_access_tokens)。

使用已有 Git 凭证或旧版混合档案时，只有确定保存的是私人令牌才选 `y`。`gits 1 -r` 会核对平台登录名，查完全部分页后再把令牌单独存入该账号的 API 凭证。选 `n` 可另填令牌。`gits 1 -r --use-git-token` 只复用一次，既不另存也不改原凭证。请勿对普通密码使用此参数。

GitHub 细粒度令牌需要目标仓库的 Metadata 读取权限，克隆私库还需 Contents 读取权限。Gitee 的令牌模式需使用能读取账号和仓库的私人令牌，启用双因素认证后 HTTPS 拉取也要使用令牌。Gitea 需要 `read:user`、`read:repository`，可选 `read:organization` 用于区分组织和协作仓库。列表只包含令牌有权读取的仓库。

```sh
gits 1 -r
```

| 编号 | 归属 | 可见性 | 仓库名 |
| --- | --- | --- | --- |
| 1 | 个人 | 公开 | dotfiles |
| 2 | 组织/团队 | 私有 | studio/api |
| 3 | 协作 | 私有 | mobile |
| 4 | 个人 | 私有 | notes |

在列表按回车查看仓库详情，确认后才克隆。归属与可见性分列显示。选择「其他 Git 服务」时可直接按地址克隆，无法用 API 列出仓库。

### 示例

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

## 🔐 认证与作用范围

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

1. **账号密码** · `--mode password`
2. **SSH 私钥** · `--mode ssh`
3. **令牌** · `--mode token`
4. **浏览器授权** · `--mode browser`

GitHub.com、Gitee、Gitea 均支持 `--mode existing`，Git 操作沿用现有凭证助手。GitHub.com 的第 1 项是已有 Git 凭证，默认选择第 3 项令牌。Gitee、Gitea 的第 5 项是已有 Git 凭证。

仅在服务器允许时使用账号密码。旧版“密码 / Token”档案默认按密码处理。要让 Git 和 API 共用一个令牌，执行 `gits -u 1 --mode token --login`。

选择平台后，支持自建的平台会显示托管方式。官方托管自动使用默认地址，仅自建服务需要填写服务器。选浏览器授权后先登录，再确认自动填入的提交姓名和邮箱、填写备注。平台未提供邮箱时需手填。按 Esc 取消授权，等待超过 5 分钟会自动退出。

GitHub、GitLab、Bitbucket、Azure DevOps 的浏览器授权通过 [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md)（GCM）完成。自建服务可能需要配置 OAuth。密码或 Token 登录也需 GCM 和系统凭证库，Linux 需 Secret Service。OpenSSH 只引用现有私钥路径。

**Gitee.com 浏览器授权** 选第 4 项或运行 `gits add --provider gitee --mode browser`。在浏览器核对账号并同意授权，回到终端确认提交信息。用 `gits 1 -r` 查看仓库，`gits -u1 --login` 重新授权，请将 `1` 换成实际编号。正常登录和刷新无需创建私人令牌或配置 Git OAuth 参数。凭证由 GCM 保存。旧版通用 OAuth 档案可继续使用，显式重新授权时会切换到新流程。

[git-switch 授权服务](https://github.com/FischelChern/git-switch/blob/main/services/gitee-oauth/README.md)负责用授权码换取令牌并交给本机 CLI。申请的权限为 `user_info` 和 `projects`。Gitee 将查看、创建和更新项目合并在 `projects` 中，列出仓库时只读取数据。

官方托管自动使用平台地址。自建服务先填网址，再选认证方式。Web 地址可带端口和部署路径，如 `https://git.example.org:8443/git`。非标准 SSH 端口可填 `ssh://git.example.org:2222`。其他主机的浏览器授权需要服务端支持并配置 [GCM 通用 OAuth](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md)。缺少配置会停止授权，不会改用密码。

仓库设置优先于全局设置，同仓库的 worktree 共享配置。确认前请核对远程地址。HTTP 会明文传输凭证，建议使用 HTTPS。编辑账号后，在需要更新的仓库重新选择编号。

> [!TIP]
> Azure DevOps 可用 `--org` 指定组织，查询 SSH 账号的仓库列表时可用 `--api-port` 指定 Web API 端口，`gits -u 1 --login` 可重新认证。请勿把密码或 Token 写进命令和地址。
>
> `gits 1 -r --api-port 8443` 只修改本次查询的 Web 端口，保留原协议和部署路径。不同 API 地址分别保存令牌。

<details>
<summary>平台和认证</summary>

| 托管平台 | 参数 | 服务器 | 浏览器授权 |
| --- | --- | --- | --- |
| GitHub | github | github.com 或 [GitHub Enterprise Server](https://docs.github.com/en/enterprise-server@latest/admin/overview/about-github-enterprise-server) | GCM，企业实例依服务器设置 |
| Gitee | gitee | gitee.com 或 [Gitee 私有化](https://next.gitee.com/professional) | 官方站点使用原生 OAuth 和配套服务，自建需通用 OAuth |
| Gitea | gitea | gitea.com 或自建域名 | 需实例支持并配置通用 OAuth |
| GitLab | gitlab | gitlab.com 或自建域名 | 自建实例需配置 [gitLabDevClientId](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/gitlab.md) |
| Bitbucket | bitbucket | bitbucket.org 或 Data Center | 云端内置，自建需兼容通用 OAuth |
| Gitblit | gitblit | 自建域名 | 需实例支持并配置通用 OAuth |
| SourceForge | sourceforge | git.code.sf.net | 使用服务器允许的 Git 认证方式，推送建议用 SSH |
| Azure DevOps | azure | dev.azure.com 或 Azure DevOps Server | 云端需填组织名，自建需兼容通用 OAuth |
| GitCode | gitcode | gitcode.com | 需实例支持并配置通用 OAuth |
| Forgejo | forgejo | Codeberg 或自建域名 | 需实例支持并配置通用 OAuth |
| 其他 Git 服务 | custom | 自定义域名和端口 | 需实例支持并配置通用 OAuth |

- **账号密码** 使用 `--mode password`。输入 Git 登录账号和密码。保存时不会发起远程读写。
- **SSH** 使用 `--mode ssh`，仅引用已有私钥绝对路径，私钥口令由 OpenSSH 或 ssh-agent 处理。默认 SSH 用户为 `git`，Gitblit 和 SourceForge 默认使用登录账号，允许通过 `--ssh-user` 修改。匹配主机时使用 `ssh -F none`，绕开 SSH 配置中的额外私钥，依赖 Host 别名或跳板机时请留意。其他主机仍走普通 SSH。
- **令牌** 使用 `--mode token`。请根据平台要求填写 Git 认证用户名和令牌。如果还需要查询仓库，请授予相应的 API 读取权限。
- **浏览器** 使用 `--mode browser`，Gitee.com 由 git-switch 接收回调，其他平台通过 [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/environment.md) 授权。请在浏览器里核对选择的账号，GitLab 返回通用认证用户名 `oauth2`，工具无法从该字段核对实际用户。自建实例可能需要管理员配置 OAuth 应用。Azure DevOps 需提供 `--org`，例如 `--org contoso`。删除本地档案不会撤销服务端授权或清除操作系统共享的单点登录。

</details>

<details>
<summary>范围与还原</summary>

- 账号元数据位于 macOS / Linux 的 `~/.config/git-switch/accounts.json`（支持 `XDG_CONFIG_HOME`）或 Windows 的 `%APPDATA%\git-switch\accounts.json`。密码和 Token 交由系统凭证库，工具不在档案和 Git URL 中保存它们。无需将凭证发给他人。
- 仓库模式写入 Git 公共目录的 `config`。同仓库的 worktree 共用设置。同一仓库中，相同服务器和协议的远程共用 HTTP 认证。SSH 密钥按主机生效。程序检查指定远程的 fetch 和 push 地址，转换协议、使用明文 HTTP 时会提示。优先使用 HTTPS。不要在仓库地址中嵌入密码或 Token。
- 全局模式仅在显式使用 `-g 编号` 后写入全局配置，保留各仓库的地址和协议。嵌入远程地址的用户名、本地设置及 Git 环境变量可能优先。要转换协议或去除旧用户名，请进入具体项目执行 `gits 编号`。
- `update` 和 `del` 不扫描磁盘重写其他仓库。修改身份或认证方式后，在需要更新的仓库重新选择编号。删除当前绑定的档案前可先执行 `gits reset` 或 `gits -g reset`。删除档案后仍可还原配置。
- 使用 Git 配置锁，在同目录校验后替换。遇到已手工修改的受管理字段、多个拉取或推送地址、冲突的主机或地址重写，会停止并提示。请先处理冲突。Gitblit 等自建服务若使用非标准路径，请直接提供服务器展示的目标协议地址。
- `-y` 可跳过切换、克隆、删除或还原时的确认，仅在明确了解目标和影响时使用。

</details>

<a name="settings"></a>

## ⚙️ 设置与卸载

`gits -s` · ↑↓ 或数字  ↵ 确认  ⌫ / Del 修改  Esc 返回

| # | 设置 | 命令速查 |
| --- | --- | --- |
| 1 | 语言 | `gits -s language` · `gits -s language zh-CN` |
| 2 | 更新 | `gits -s update` |
| 3 | 卸载 | `gits -s uninstall` |

运行 `gits -s` 选择语言、更新或卸载。通过 npm 或 Cargo 安装的程序可从 [GitHub Releases](https://github.com/FischelChern/git-switch/releases) 检查并校验更新。卸载时可保留账号，或一并清理档案、托管凭证、本地清单和偏好设置。外部凭证、SSH 私钥文件和 Git 配置会保留。要解除绑定，请先执行对应的恢复命令。

<a name="development"></a>

## 🛠️ 开发与测试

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
