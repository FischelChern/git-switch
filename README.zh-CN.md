# git-switch

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [Français](README.fr.md) · [Español](README.es.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md)

按仓库切换 Git 身份和认证，支持全局默认账号和按编号克隆。两个命令共用账号档案，Git 原有的 `git switch` 继续切换分支。

## 安装与更新

本工具使用 Rust 编写。请安装 Git，使用 SSH 时还需 OpenSSH。使用 Node.js 18+ 和 npm，下面的命令会从 GitHub Releases 下载最新正式版，支持 macOS、Linux 和 Windows 的 x64 与 arm64。全局安装会注册 `git-switch` 和 `gits`。如果 npm 命令目录不在用户 PATH 中，会自动补齐，新开终端即可生效。执行 `gits -s update` 更新程序，重复安装命令也会更新 npm 启动器。

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
git-switch --version
```

首个正式版发布前，或需要从源码编译时，请安装稳定版 Rust，在源码目录执行以下命令。两种安装方式任选一种。

```sh
cargo install --path . --locked
```

## 快速上手

命令行默认简体中文，选择的语言会保存，所有帮助入口都会跟随。可以在任意目录添加账号，然后进入 Git 仓库选择编号。示例使用 1 号账号。例如，`gits -s language en` 切到英文，`gits -s language zh-CN` 切回简体中文。

`↑↓ 或数字  ↵ 确认  ⌫ / Del 修改  Esc 返回`

在 `gits -l` 用 ↑↓ 或输入编号选择账号。按 `Enter` 查看详情，按 `U` 修改，按 `Esc` 返回。修改后仍选中原账号。添加或修改时，`Esc` 返回上一步，`Ctrl+C` 退出整个操作。密码或 Token 退回后需重新输入。

`U` 和 `D` 只在账号列表生效。按 `D` 后核对账号和删除范围，输入 `y` 再按回车才能删除。直接回车、`N` 或 `Esc` 都会保留账号。

删除后账号编号从 1 开始连续排列。所有数字命令都以最新的 `gits -l` 为准，已有仓库绑定保持不变。脚本里写死的编号可能指向其他账号。

选择平台后，支持自建的平台会显示托管方式。官方托管自动使用默认地址，仅自建服务需要填写服务器。选浏览器授权后先登录，再确认自动填入的提交姓名和邮箱、填写备注。平台未提供邮箱时需手填。按 Esc 取消授权，等待超过 5 分钟会自动退出。

```sh
gits -s language zh-CN
gits -h
gits -a
gits -l
gits 1
gits current
```

## 命令速查

| 命令速查 | 简写 / 范围 | 用途 |
| --- | --- | --- |
| `gits add` | `gits -a` | 添加凭证 |
| `gits list` | `gits -l` | 查看账号列表 |
| `gits list 1` | `gits -l 1` | Git 账号详情 |
| `gits get` | `gits -g` | 本机 Git 账号与配置 |
| `gits update 2` | `gits -u 2` | 修改账号或凭证 |
| `gits del 2` | `gits -d 2` | 删除账号和托管凭证 |
| `gits 1` | `git-switch 1` | 切换当前仓库账号 |
| `gits --global 1` | `gits -g 1` | 全局默认 |
| `gits 1 repo list` | `gits 1 -r / gits 1 -r -l` | 列出所有拥有和参与的仓库 |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | 按上次列表的编号克隆 |
| `gits 1 clone URL` | `gits 1 -c URL` | 用指定账号克隆并绑定 |
| `gits 1 -r --ask-token` | — | 仅本次查询仓库时输入 API Token，不保存 |
| `gits current` | `gits -g current` | 当前绑定 |
| `gits reset` | `gits -g reset` | 恢复绑定前的配置 |
| `gits setting` | `gits -s` | 设置 |
| `gits --version` | `gits -v` | 显示版本 |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

`gits get` 或不带编号的 `gits -g` 会扫描当前用户主目录和附加目录，自动将可识别的 Git 身份去重导入 `gits list`，保留已有备注。跳过隐藏目录、系统缓存、依赖和工具自身。只导入身份信息，不读取或复制密码、Token、私钥内容。仅有提交邮箱时无法确定平台登录名，请用 `gits -u 编号` 补全「待确认」记录后再切换。`gits -g 3` 仍设置 3 号为全局默认。

在 `gits -l` 选择账号，或用 `gits -l 1` 直接查看详情。本地仓库按名称、路径和账号来源展示，区分项目绑定与全局默认，不会跳转目录。只读扫描 `~/WorkSpace`、当前仓库和曾经切换或克隆的项目。可用 `GIT_SWITCH_SCAN_ROOTS` 添加根目录，macOS 和 Linux 用冒号分隔，Windows 用分号分隔。扫描跳过 Git 内部目录、工具自身、符号链接和常见依赖及构建目录。

仓库编号属于该账号最近一次成功的查询结果，刷新后可能变化。列表合并个人、协作和组织仓库，包含有权访问的私有项目。SSH 档案查列表还需 API Token，临时输入不会保存。

```sh
gits 1 -r
gits 1 -r -c 2
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

## 认证与作用范围

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

`1` 账号密码 / Token · `2` 浏览器授权 · `3` SSH 私钥 · `4` 已有 Git 凭证

GitHub、GitLab、Bitbucket、Azure DevOps 的浏览器授权通过 [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md)（GCM）完成。自建服务可能需要配置 OAuth。密码或 Token 登录也需 GCM 和系统凭证库，Linux 需 Secret Service。SSH 只引用现有私钥路径。已有凭证模式复用 Git 助手。

官方托管自动使用平台地址。自建服务先填网址，再选认证方式。Web 地址可带端口和部署路径，如 `https://git.example.org:8443/git`。非标准 SSH 端口可填 `ssh://git.example.org:2222`。其他主机的浏览器授权需要服务端支持并配置 [GCM 通用 OAuth](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md)。缺少配置会停止授权，不会改用密码。

仓库设置优先于全局设置，同仓库的 worktree 共享配置。确认前请核对远程地址。HTTP 会明文传输凭证，建议使用 HTTPS。编辑账号后，在需要更新的仓库重新选择编号。

## 设置与卸载

`gits -s` · ↑↓ 或数字  ↵ 确认  ⌫ / Del 修改  Esc 返回

```sh
gits -s
gits -s update
gits -s uninstall
```

菜单从 [GitHub Releases](https://github.com/FischelChern/git-switch/releases) 检查正式版并校验安装包的 SHA-256、包名和版本。尚无正式版时可通过源码更新。卸载菜单可选择保留账号，或删除本地档案和托管凭证。外部凭证、SSH 私钥和 Git 配置都会保留。如需撤销绑定，请先在每个已绑定仓库分别运行 `gits reset`。如果还设置了全局默认账号，再运行一次 `gits -g reset`。仅卸载 npm 程序可执行以下命令。

```sh
npm uninstall -g @fischelchern/git-switch
```

## 平台和认证

| 托管平台 | 参数 | 服务器 | 浏览器授权 |
| --- | --- | --- | --- |
| GitHub | github | github.com 或 [GitHub Enterprise Server](https://docs.github.com/en/enterprise-server@latest/admin/overview/about-github-enterprise-server) | GCM，企业实例依服务器设置 |
| Gitee | gitee | gitee.com 或 [Gitee 私有化](https://next.gitee.com/professional) | 需实例支持并配置通用 OAuth |
| Gitea | gitea | gitea.com 或自建域名 | 需实例支持并配置通用 OAuth |
| GitLab | gitlab | gitlab.com 或自建域名 | 自建实例需配置 [gitLabDevClientId](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/gitlab.md) |
| Bitbucket | bitbucket | bitbucket.org 或 Data Center | 云端内置，自建需兼容通用 OAuth |
| Gitblit | gitblit | 自建域名 | 需实例支持并配置通用 OAuth |
| SourceForge | sourceforge | git.code.sf.net | 使用服务器允许的 Git 认证方式，推送建议用 SSH |
| Azure DevOps | azure | dev.azure.com 或 Azure DevOps Server | 云端需填组织名，自建需兼容通用 OAuth |
| GitCode | gitcode | gitcode.com | 需实例支持并配置通用 OAuth |
| Forgejo | forgejo | Codeberg 或自建域名 | 需实例支持并配置通用 OAuth |
| 其他 Git 服务 | custom | 自定义域名和端口 | 需实例支持并配置通用 OAuth |

- **密码 / Token** 使用 `--mode token`。按平台要求填写 Git 的认证用户名和 Token。部分服务已停用账号密码，权限和有效期由服务器决定。保存时不会发起远程读写。
- **浏览器** 使用 `--mode browser`，通过 [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/environment.md) 授权。请在浏览器里核对选择的账号，GitLab 返回通用认证用户名 `oauth2`，工具无法从该字段核对实际用户。自建实例可能需要管理员配置 OAuth 应用。Azure DevOps 需提供 `--org`，例如 `--org contoso`。删除本地档案不会撤销服务端授权或清除操作系统共享的单点登录。
- **SSH** 使用 `--mode ssh`，仅引用已有私钥绝对路径，私钥口令由 OpenSSH 或 ssh-agent 处理。默认 SSH 用户为 `git`，Gitblit 和 SourceForge 默认使用登录账号，允许通过 `--ssh-user` 修改。匹配主机时使用 `ssh -F none`，绕开 SSH 配置中的额外私钥，依赖 Host 别名或跳板机时请留意。其他主机仍走普通 SSH。
- **已有凭证** 使用 `--mode existing`，复用系统 Git 助手并提供登录用户名。助手需能按用户名匹配。该模式不导入、不删除外部凭证。

## 范围与还原

- 账号元数据位于 macOS / Linux 的 `~/.config/git-switch/accounts.json`（支持 `XDG_CONFIG_HOME`）或 Windows 的 `%APPDATA%\git-switch\accounts.json`。密码和 Token 交由系统凭证库，工具不在档案和 Git URL 中保存它们。无需将凭证发给他人。
- 仓库模式写入 Git 公共目录的 `config`。同仓库的 worktree 共用设置。同一仓库中，相同服务器和协议的远程共用 HTTP 认证。SSH 密钥按主机生效。程序检查指定远程的 fetch 和 push 地址，转换协议、使用明文 HTTP 时会提示。优先使用 HTTPS。不要在仓库地址中嵌入密码或 Token。
- 全局模式仅在显式使用 `-g` 后写入全局配置，保留各仓库的地址和协议。嵌入远程地址的用户名、本地设置及 Git 环境变量可能优先。要转换协议或去除旧用户名，请进入具体项目执行 `gits 编号`。
- `update` 和 `del` 不扫描磁盘重写其他仓库。修改身份或认证方式后，在需要更新的仓库重新选择编号。删除当前绑定的档案前可先执行 `gits reset` 或 `gits -g reset`。删除档案后仍可还原配置。
- 使用 Git 配置锁，在同目录校验后替换。遇到已手工修改的受管理字段、多个拉取或推送地址、冲突的主机或地址重写，会停止并提示。请先处理冲突。Gitblit 等自建服务若使用非标准路径，请直接提供服务器展示的目标协议地址。
- `-y` 可跳过切换、克隆、删除或还原时的确认，仅在明确了解目标和影响时使用。

## 开发与测试

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
npm test
npm pack --ignore-scripts
```

[Apache-2.0](LICENSE)
