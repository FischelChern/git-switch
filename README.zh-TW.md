# git-switch

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [Français](README.fr.md) · [Español](README.es.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md)

依儲存庫切換 Git 帳號，設定全域預設帳號並依編號複製儲存庫。兩個指令共用帳號資料，Git 的 `git switch` 仍用來切換分支。

## 安裝與更新

本工具以 Rust 開發。請安裝 Git，使用 SSH 時另需 OpenSSH。透過 Node.js 18+ 和 npm，以下指令會從 GitHub Releases 下載最新正式版，支援 macOS、Linux 和 Windows 的 x64 與 arm64。全域安裝會註冊 `git-switch` 和 `gits`，並在必要時將 npm 指令目錄加入使用者 PATH。重新開啟終端機即可生效。使用 `gits -s update` 更新程式，再次安裝也會更新 npm 啟動器。

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
git-switch --version
```

首個正式版發行前，或需要從原始碼建置時，請安裝穩定版 Rust，在原始碼目錄執行以下指令。請擇一安裝。

```sh
cargo install --path . --locked
```

## 快速開始

預設介面為簡體中文。選擇語言後會儲存偏好，所有說明頁皆會套用。可在任意目錄新增帳號，再進入 Git 儲存庫選擇編號。以下以帳號 1 為例。

`↑↓ 或數字  ↵ 確認  ⌫ / Del 修改  Esc 返回`

在 `gits -l` 用 ↑↓ 或輸入編號選擇帳號。按 `Enter` 查看詳情，按 `U` 修改，按 `Esc` 返回。修改後仍選取原帳號。新增或修改時，`Esc` 返回上一步，`Ctrl+C` 退出整個操作。密碼或 Token 返回後需重新輸入。

`U` 和 `D` 只在帳號清單生效。按 `D` 後核對帳號及刪除範圍，輸入 `y` 再按 Enter 才會刪除。直接按 Enter、`N` 或 `Esc` 都會保留帳號。

刪除後帳號編號從 1 開始連續排列。所有數字指令都以最新的 `gits -l` 為準，已有的儲存庫綁定保持不變。指令碼中寫死的編號可能指向其他帳號。

選擇平台後，支援自架的平台會顯示託管方式。選擇官方託管會自動使用預設位址，只有自架服務需要輸入伺服器。瀏覽器授權成功後，確認自動填入的提交姓名和電子郵件並輸入備註。若平台沒有提供電子郵件，請自行輸入。按 Esc 取消授權，等待超過 5 分鐘會自動退出。

```sh
gits -s language zh-TW
gits -h
gits -a
gits -l
gits 1
gits current
```

## 指令速查

| 指令速查 | 簡寫 / 範圍 | 用途 |
| --- | --- | --- |
| `gits add` | `gits -a` | 新增憑證 |
| `gits list` | `gits -l` | 檢視帳號清單 |
| `gits list 1` | `gits -l 1` | Git 帳號詳細資料 |
| `gits get` | `gits -g` | 本機 Git 帳號與設定 |
| `gits update 2` | `gits -u 2` | 修改帳號或憑證 |
| `gits del 2` | `gits -d 2` | 刪除帳號和代管憑證 |
| `gits 1` | `git-switch 1` | 切換目前儲存庫帳號 |
| `gits --global 1` | `gits -g 1` | 全域預設 |
| `gits 1 repo list` | `gits 1 -r / gits 1 -r -l` | 列出所有擁有和參與的儲存庫 |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | 依上次清單編號複製 |
| `gits 1 clone URL` | `gits 1 -c URL` | 以指定帳號複製並綁定 |
| `gits 1 -r --ask-token` | — | 僅本次查詢儲存庫時輸入 API Token，不儲存 |
| `gits current` | `gits -g current` | 目前綁定 |
| `gits reset` | `gits -g reset` | 還原綁定前的設定 |
| `gits setting` | `gits -s` | 設定 |
| `gits --version` | `gits -v` | 顯示版本 |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

`gits get` 或不帶編號的 `gits -g` 會掃描目前使用者的家目錄和額外目錄，將可辨識的 Git 身分去重後自動匯入 `gits list`，保留原有備註。略過隱藏目錄、快取、相依套件及工具本身。不匯入密碼、Token 或私鑰內容。提交信箱無法證明登入名稱。請用 `gits -u 編號` 補齊「待確認」項目。`gits -g 3` 仍會將 3 號設為全域預設。

在 `gits -l` 選擇帳號，或用 `gits -l 1` 直接查看詳細資料。清單列出儲存庫名稱、路徑及專案綁定或全域預設。程式唯讀掃描 `~/WorkSpace`、目前儲存庫和曾經切換或複製的專案。可用 `GIT_SWITCH_SCAN_ROOTS` 新增目錄。

編號來自該帳號最近一次成功取得的清單，重新整理後可能改變。清單包含個人、協作和組織的儲存庫，也包括有權存取的私有項目。SSH 帳號還需要 API Token 才能查詢，臨時輸入不會儲存。

```sh
gits 1 -r
gits 1 -r -c 2
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

## 驗證與範圍

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

`1` 帳號密碼 / Token · `2` 瀏覽器授權 · `3` SSH 私鑰 · `4` 現有 Git 憑證

GitHub、GitLab、Bitbucket、Azure DevOps 的瀏覽器登入使用 [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md)（GCM）。自架服務可能需要設定 OAuth。密碼或 Token 也需要 GCM 和系統憑證庫，Linux 需要 Secret Service。SSH 只引用現有私鑰路徑。現有憑證模式會沿用 Git 憑證助手。

官方託管自動使用平台位址。自架服務請先輸入網址，再選認證方式。網址可含連接埠和部署路徑，例如 `https://git.example.org:8443/git`。非標準 SSH 連接埠可填 `ssh://git.example.org:2222`。其他主機的瀏覽器授權需要伺服器支援並設定 [GCM 通用 OAuth](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md)。設定不足時會停止授權。

儲存庫設定優先於全域設定。同一儲存庫的 worktree 共用設定。確認前請核對遠端網址。HTTP 會以明文傳送憑證，建議使用 HTTPS。編輯帳號後請在相關儲存庫重新選擇編號。

## 設定與解除安裝

`gits -s` · ↑↓ 或數字  ↵ 確認  ⌫ / Del 修改  Esc 返回

```sh
gits -s
gits -s update
gits -s uninstall
```

更新選單查詢 [GitHub Releases](https://github.com/FischelChern/git-switch/releases) 正式版並驗證 SHA-256、套件名稱和版本。尚無正式版時可從原始碼更新。解除安裝時可保留帳號或刪除本機帳號和代管憑證，外部憑證、SSH 私鑰與 Git 設定會保留。若要還原綁定，請在每個已綁定的儲存庫執行 `gits reset`。若有全域預設，再執行一次 `gits -g reset`。僅移除 npm 安裝可執行下列指令。

```sh
npm uninstall -g @fischelchern/git-switch
```

## 開發與測試

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
npm test
npm pack --ignore-scripts
```

[Apache-2.0](LICENSE)
