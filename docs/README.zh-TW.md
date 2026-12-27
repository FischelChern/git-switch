<div align="center">

# 🔀 git-switch

依儲存庫切換 Git 帳號，設定全域預設帳號並依編號複製儲存庫。兩個指令共用帳號資料，Git 的 `git switch` 仍用來切換分支。

[![GitHub Release](https://img.shields.io/github/v/release/FischelChern/git-switch?logo=github&color=2563eb)](https://github.com/FischelChern/git-switch/releases/latest) [![npm](https://img.shields.io/npm/v/@fischelchern/git-switch?logo=npm&color=cb3837)](https://www.npmjs.com/package/@fischelchern/git-switch) [![Rust](https://img.shields.io/badge/Rust-stable-73452d?logo=rust)](https://www.rust-lang.org/) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-16704a)](https://github.com/FischelChern/git-switch/blob/main/LICENSE)

[**🚀 Releases**](https://github.com/FischelChern/git-switch/releases) · [**npm**](https://www.npmjs.com/package/@fischelchern/git-switch) · [**SHA256SUMS**](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS)

[English](https://github.com/FischelChern/git-switch/blob/main/README.md) · [简体中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-CN.md) · [繁體中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-TW.md) · [Français](https://github.com/FischelChern/git-switch/blob/main/docs/README.fr.md) · [Español](https://github.com/FischelChern/git-switch/blob/main/docs/README.es.md) · [हिन्दी](https://github.com/FischelChern/git-switch/blob/main/docs/README.hi.md) · [العربية](https://github.com/FischelChern/git-switch/blob/main/docs/README.ar.md) · [বাংলা](https://github.com/FischelChern/git-switch/blob/main/docs/README.bn.md) · [Português](https://github.com/FischelChern/git-switch/blob/main/docs/README.pt.md) · [Bahasa Indonesia](https://github.com/FischelChern/git-switch/blob/main/docs/README.id.md)

</div>

[📥 安裝](#install) · [🚀 快速開始](#quickstart) · [⌨️ 指令速查](#commands) · [👤 帳號管理](#accounts) · [📚 儲存庫與複製](#repositories) · [🔐 驗證](#authentication) · [⚙️ 設定](#settings) · [🛠️ 開發](#development)

> [!NOTE]
> [v1.2.0](https://github.com/FischelChern/git-switch/releases/tag/v1.2.0) 支援 Gitee.com 網頁授權，也可在 GitHub、Gitee 和 Gitea 沿用現有的 Git 認證。加上 `--ask-token` 即可單次查詢儲存庫，無需儲存權杖。

<a name="install"></a>

## 📥 安裝與更新

**macOS、Windows 和 Linux · x64 與 ARM64**

先安裝 Git，再選擇一種安裝方式。npm 需要 Node.js 18 以上版本。安裝程式從 GitHub Releases 下載最新正式版，核對 SHA-256 和版本號。若使用者 PATH 缺少 npm 全域指令目錄，會自動補上。重新開啟終端機即可生效。

### 📦 [npm](https://www.npmjs.com/package/@fischelchern/git-switch)

```sh
npm install -g @fischelchern/git-switch
git-switch --version
gits -v
```

| 更新 | 解除安裝 |
| --- | --- |
| `npm update -g @fischelchern/git-switch` · `npm install -g @fischelchern/git-switch@latest` | `npm uninstall -g @fischelchern/git-switch` |

套件名稱須保留 `@fischelchern/`。安裝後可用 `git-switch` 或 `gits`。若只要更新原生程式，執行 `gits -s update`。若 npm 封鎖安裝指令碼，請允許此套件的 `postinstall`，再執行 `npm rebuild -g @fischelchern/git-switch`。

Bash 的登入及互動式終端機都會載入 npm 指令目錄。若 PATH 中較前面的目錄有舊版，終端機仍會優先使用舊版。版本不符時，請在 Bash 或 Zsh 執行 `type -a gits git-switch`，或在 PowerShell 執行 `Get-Command gits, git-switch -All`，查看指令的實際路徑。

> [!TIP]
> [Node.js 22 系列的 22.21 以上版本及 24 以上版本](https://nodejs.org/en/learn/http/enterprise-network-configuration)安裝時會沿用 `HTTPS_PROXY` 和 `NO_PROXY`。若要關閉自動代理，請設定 `NODE_USE_ENV_PROXY=0`。舊版 Node.js 維持直接連線。npm 11.21 可加上 [`--allow-scripts=@fischelchern/git-switch`](https://docs.npmjs.com/cli/v11/commands/npm-install/#allow-scripts)，只在這次安裝允許此套件執行指令碼。
>
> 遇到暫時的網路故障，安裝程式最多嘗試三次。如果提示版本資訊或原生程式下載失敗，請檢查網路與代理伺服器設定後再安裝。校驗值或版本不符時，安裝會立即停止。

<details>
<summary>透過 GitHub 原始碼封存檔安裝</summary>

可直接從主分支安裝 npm 啟動程式，原生程式仍從正式 Release 下載。

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
```

</details>

### 💾 [直接下載 · Releases](https://github.com/FischelChern/git-switch/releases/latest)

| OS | x64 | ARM64 |
| --- | --- | --- |
| macOS | [macOS x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-x86_64) | [macOS ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-aarch64) |
| Linux | [Linux x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-x86_64) | [Linux ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-aarch64) |
| Windows | [Windows x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-x86_64.exe) | [Windows ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-aarch64.exe) |

使用 [`SHA256SUMS`](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS) 核對檔案。將下載的檔案重新命名為 `git-switch`，Windows 使用 `git-switch.exe`。macOS 和 Linux 需加上執行權限。將檔案放入 PATH 中的目錄，再複製一份命名為 `gits` 或 `gits.exe` 即可使用短指令。手動安裝的兩個檔案需自行替換或移除。

### 🦀 從原始碼建置

安裝穩定版 Rust 和 Cargo，在專案根目錄執行下列指令，同時安裝兩個入口。

```sh
cargo install --path . --locked
```

<a name="quickstart"></a>

## 🚀 快速開始

預設介面為簡體中文。選擇語言後會儲存偏好，所有說明頁皆會套用。可在任意目錄新增帳號，再進入 Git 儲存庫選擇編號。以下以帳號 1 為例。

```sh
gits -s language zh-TW
gits -h
gits -a
gits -l
```

### 帳號清單範例

```text
編號  Git 平台  使用者名稱  帳號       備註
1     GitHub    Alex Chen   alex-dev   個人
2     GitLab    Alex Chen   alex-work  工作
```

`↑↓ 或數字選擇  Enter 詳情  U 修改  D 刪除  Esc 返回`

### 進入現有專案後

請依目前的帳號編號選擇。下例將 1 號帳號套用至目前儲存庫並檢視實際身分。

```sh
gits 1
gits current
```

可用 `gits 1 --remote upstream` 指定遠端。`gits -g 1` 設定全域預設帳號並保留遠端網址。`gits reset` 還原目前儲存庫的設定，`gits -g reset` 還原全域設定。

<a name="commands"></a>

## ⌨️ 指令速查

| 指令速查 | 簡寫 / 範圍 | 用途 |
| --- | --- | --- |
| `gits` | `git-switch` | 在終端機選擇要套用的帳號 |
| `gits add` | `gits -a` | 新增憑證 |
| `gits list` | `gits -l` | 檢視帳號清單 |
| `gits list 1` | `gits -l 1` | Git 帳號詳細資料 |
| `gits get` | `gits -g` | 掃描本機專案，自動匯入可辨識的 Git 身分 |
| `gits update 2` | `gits -u 2` | 修改帳號或憑證 |
| `gits del` / `gits del 2` | `gits -d` / `gits -d 2` | 刪除帳號和代管憑證 |
| `gits 1` | `git-switch 1` | 切換目前儲存庫帳號 |
| `gits --global 1` | `gits -g 1` | 全域預設 |
| `gits 1 repo list` | `gits 1 -r` / `gits 1 -r -l` | 列出所有擁有和參與的儲存庫 |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | 依上次清單編號複製 |
| `gits 1 clone URL` | `gits 1 -c URL` | 以指定帳號複製並綁定 |
| `gits 1 -r --ask-token` | — | 僅本次查詢儲存庫時輸入 API Token，不儲存 |
| `gits 1 -r --use-git-token` | — | 確認現有 Git 憑證為權杖，僅本次用於 API，不另存 |
| `gits current` | `gits -g current` | 目前綁定 |
| `gits reset` | `gits -g reset` | 還原綁定前的設定 |
| `gits setting` | `gits -s` | 設定 |
| `gits --version` | `gits -v` | 顯示版本 |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

<a name="accounts"></a>

## 👤 帳號管理

### `gits -l`

在 `gits -l` 用 ↑↓ 或輸入編號選擇帳號。按 `Enter` 查看詳情，按 `U` 修改，按 `Esc` 返回。修改後仍選取原帳號。新增或修改時，`Esc` 返回上一步，`Ctrl+C` 退出整個操作。密碼或 Token 返回後需重新輸入。

`U` 和 `D` 只在帳號清單生效。按 `D` 後核對帳號及刪除範圍，輸入 `y` 再按 Enter 才會刪除。直接按 Enter、`N` 或 `Esc` 都會保留帳號。

> [!IMPORTANT]
> 刪除後帳號編號從 1 開始連續排列。所有數字指令都以最新的 `gits -l` 為準，已有的儲存庫綁定保持不變。指令碼中寫死的編號可能指向其他帳號。

修改或刪除帳號不會批次改寫儲存庫。修改後請在專案內重新套用。已刪除帳號的原綁定在 `gits current` 中顯示為 `—`。

### `gits get` · `gits -g`

`gits get` 或不帶編號的 `gits -g` 會掃描目前使用者的家目錄和額外目錄，將可辨識的 Git 身分去重後自動匯入 `gits list`，保留原有備註。略過隱藏目錄、快取、相依套件及工具本身。不匯入密碼、Token 或私鑰內容。提交信箱無法證明登入名稱。請用 `gits -u 編號` 補齊「待確認」項目。`gits -g 3` 仍會將 3 號設為全域預設。

在 `gits -l` 選擇帳號，或用 `gits -l 1` 直接查看詳細資料。清單列出儲存庫名稱、路徑及專案綁定或全域預設。程式唯讀掃描 `~/WorkSpace`、目前儲存庫和曾經切換或複製的專案。可用 `GIT_SWITCH_SCAN_ROOTS` 新增目錄。

<a name="repositories"></a>

## 📚 儲存庫與複製

編號來自該帳號最近一次成功取得的清單，重新整理後可能改變。清單包含個人、協作和組織的儲存庫，也包括有權存取的私有項目。

使用帳號密碼或 SSH 時，第一次執行 `gits 1 -r` 會另外要求輸入可讀取儲存庫的 API 權杖，輸入內容不會顯示。查詢成功後，Git Credential Manager 會將權杖存入該帳號的系統認證存放區，與 Git 密碼和 SSH 私鑰分開。下次查詢會自動沿用。若伺服器拒絕已儲存的權杖，可輸入新權杖或按 `Esc` 返回。Gitblit 的 RPC 介面使用帳號密碼進行 HTTP Basic 驗證。

權杖和瀏覽器授權模式會沿用登入憑證。`gits 1 -r --ask-token` 只在本次查詢使用臨時權杖，不會覆寫已儲存的憑證。手動提供 Gitee 權杖時，請填寫同一帳號的[私人權杖](https://gitee.com/profile/personal_access_tokens)。

使用現有 Git 憑證或舊版混合帳號時，僅在確定儲存的是私人權杖時選 `y`。`gits 1 -r` 會核對登入名稱，讀完所有分頁後才另存此帳號的 API 權杖。選 `n` 可另填權杖。`gits 1 -r --use-git-token` 僅使用一次，不另存。請勿對密碼使用此參數。

GitHub 細粒度權杖需有 Metadata 讀取權限，複製私有儲存庫還需 Contents 讀取權限。Gitee 的權杖模式需要可讀取帳號和儲存庫的私人權杖，啟用雙因素驗證後 HTTPS 也要使用權杖。Gitea 需 `read:user` 和 `read:repository`，可選用 `read:organization` 來識別組織。

```sh
gits 1 -r
```

| 編號 | 歸屬 | 可見性 | 儲存庫名稱 |
| --- | --- | --- | --- |
| 1 | 個人 | 公開 | dotfiles |
| 2 | 組織/團隊 | 私有 | studio/api |
| 3 | 協作 | 私有 | mobile |
| 4 | 個人 | 私有 | notes |

在清單按 Enter 查看儲存庫詳情，確認後才會複製。歸屬與可見性分欄顯示。「其他 Git 服務」可透過網址複製，無法使用 API 列出儲存庫。

### 範例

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

## 🔐 驗證與範圍

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

1. **帳號密碼** · `--mode password`
2. **SSH 私鑰** · `--mode ssh`
3. **權杖** · `--mode token`
4. **瀏覽器授權** · `--mode browser`

GitHub.com、Gitee、Gitea 支援 `--mode existing`，Git 操作沿用現有憑證助手。GitHub.com 第 1 項是現有 Git 憑證，預設選第 3 項權杖。Gitee、Gitea 的第 5 項是現有 Git 憑證。

僅在伺服器允許時使用帳號密碼。舊版的「密碼 / Token」帳號預設視為使用密碼。若要讓 Git 和 API 共用權杖，請執行 `gits -u 1 --mode token --login`。

選擇平台後，支援自架的平台會顯示託管方式。選擇官方託管會自動使用預設位址，只有自架服務需要輸入伺服器。瀏覽器授權成功後，確認自動填入的提交姓名和電子郵件並輸入備註。若平台沒有提供電子郵件，請自行輸入。按 Esc 取消授權，等待超過 5 分鐘會自動退出。

GitHub、GitLab、Bitbucket、Azure DevOps 的瀏覽器登入使用 [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md)（GCM）。自架服務可能需要設定 OAuth。密碼或 Token 也需要 GCM 和系統憑證庫，Linux 需要 Secret Service。OpenSSH 只引用現有私鑰路徑。

**Gitee.com** 可用 `gits add --provider gitee --mode browser` 登入。使用者不必建立私人權杖或設定 Git OAuth。

[git-switch 授權服務](https://github.com/FischelChern/git-switch/blob/main/services/gitee-oauth/README.md)會將授權碼換成權杖並交給本機 CLI。申請的權限為 `user_info` 和 `projects`。Gitee 將檢視、建立和更新專案合併在 `projects` 中，列出儲存庫時只會讀取資料。

官方託管自動使用平台位址。自架服務請先輸入網址，再選認證方式。網址可含連接埠和部署路徑，例如 `https://git.example.org:8443/git`。非標準 SSH 連接埠可填 `ssh://git.example.org:2222`。其他主機的瀏覽器授權需要伺服器支援並設定 [GCM 通用 OAuth](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md)。設定不足時會停止授權。

儲存庫設定優先於全域設定。同一儲存庫的 worktree 共用設定。確認前請核對遠端網址。HTTP 會以明文傳送憑證，建議使用 HTTPS。編輯帳號後請在相關儲存庫重新選擇編號。

> [!TIP]
> Azure DevOps 可用 `--org` 指定組織，SSH 帳號可用 `--api-port` 指定 Web API 連接埠。執行 `gits -u 1 --login` 可重新驗證。請勿在命令或網址中填入密碼或 Token。
>
> `gits 1 -r --api-port 8443` 只變更這次查詢的 Web 連接埠，保留原通訊協定和部署路徑。不同 API 位址的權杖會分開儲存。

<a name="settings"></a>

## ⚙️ 設定與解除安裝

`gits -s` · ↑↓ 或數字  ↵ 確認  ⌫ / Del 修改  Esc 返回

| # | 設定 | 指令速查 |
| --- | --- | --- |
| 1 | 設定語言 | `gits -s language` · `gits -s language zh-TW` |
| 2 | 檢查更新 | `gits -s update` |
| 3 | 解除安裝 | `gits -s uninstall` |

執行 `gits -s` 選擇語言、更新或解除安裝。npm 或 Cargo 安裝的程式可從 [GitHub Releases](https://github.com/FischelChern/git-switch/releases) 檢查並驗證更新。解除安裝可保留帳號，或一併清除帳號、代管憑證、本機清單及偏好設定。外部憑證、SSH 私鑰與 Git 設定都會保留。要解除綁定，請先執行對應的還原指令。

<a name="development"></a>

## 🛠️ 開發與測試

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
