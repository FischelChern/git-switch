# 任务清单

与 `AGENTS.md` 第 9 节同步维护。**P0 未清空前不进入新特性开发。**
状态：`todo` / `doing` / `done` / `blocked`

## P0 — 回归遗漏（用户明确要求过，原型中已丢失）

| ID | 任务 | 验收标准 | 状态 |
|---|---|---|---|
| P0-1 | 项目级 `user.name` / `user.email` 覆盖：数据模型加 `IdentityOverride`，详情面板加开关与输入框，写入/清除 `.git/config` | 见 requirements R2.3 的 4 条 AT | done |
| P0-2 | 修正「认证」语义：认证方式属于身份；项目详情只读展示，修改走身份编辑弹窗（`identity.save`） | done |
| P0-3 | 凭据状态可见 + 测试连接 | 新增身份后显示「已保存/未保存」，可点「测试连接」得到真实结果 | done |
| P0-4 | 界面与 demo 一致（改用 `wry` 承载 `ui/`，删除 egui 实现） | 视觉与 `demo/index.html` 1:1 | done |

## P1 — 有壳无实现

| ID | 任务 | 状态 |
|---|---|---|
| P1-16 | 提交记录分页（`git log --all` 200/页 + 加载更多） | done |
| P1-13 | Pull requests：列表 / 合并（merge·squash）/ 检出为本地分支 | done |
| P1-17 | Issue 管理：列表 / 新建 / 关闭·重开 / 评论（需身份保存 Token） | done |
| P1-14 | 克隆弹窗「拉取参与的项目」仍用示例列表 | todo |
| P1-15 | 合并 / 变基（`repo.op merge|rebase`，弹窗选分支） | done |
| P1-1 | 搜索框接事件，按平台/身份/项目过滤 | done |
| P1-2 | 「扫描本地仓库」真实扫描指定目录 | done |
| P1-3 | 提交弹窗（message 输入，空值拦截） | done |
| P1-4 | Diff 走真实 `git diff`（`repo.diff`，左右/上下布局） | done |
| P1-5 | README 读本地 `README.md` | done |
| P1-6 | 文件视图加「全部文件 / 仅变更」切换 | todo |
| P1-7 | 克隆「克隆到」加目录选择器 | done |
| P1-8 | 分支新建 / 检出 / 删除 / 重命名（`branch.*` 命令 + git 页 chip 操作） | done |
| P1-9 | 标签创建 / 删除（`tag.*` 命令 + git 页 chip 操作） | done |
| P1-10 | 项目 / 身份 / 平台 的删除与编辑入口 | todo |
| P1-11 | 代码编辑器：语法高亮 + 行内 blame + 保存/放弃 | done |
| P1-12 | 克隆弹窗接入真实 `git clone`，成功后立即写入身份并加入配置 | done |
| P1-18 | demo v11：PR/issue 详情页（`issue.detail` / `pull.detail` 后端命令已备，UI 待接） | todo |
| P1-19 | demo v11：ui/app.js 接线（编辑/删除、全部文件、搜索过滤、分支重命名、PR/issue 详情）——**等用户确认 demo v11 后实施** | todo |

## P2 — 真实使用缺口

| ID | 任务 | 状态 |
|---|---|---|
| P2-1 | 合并冲突检测与解决界面 | todo |
| P2-2 | git 命令失败的统一错误呈现（`bridge` 回传 stderr，终端与提示条展示真实错误） | done |
| P2-3 | reflog 与「撤销上一次操作」（`repo.reflog` / `repo.reset` / `repo.discard`） | done |
| P2-4 | 项目平台与 remote 域名不一致的检测提示 | todo |
| P2-5 | 同 host 多平台的歧义消解 | todo |
| P2-6 | 右键菜单（复制路径、在 Finder/终端打开） | todo |
| P2-7 | 首次启动引导（扫描目录 / 示例数据） | done |

## P3 — 工程化

| ID | 任务 | 状态 |
|---|---|---|
| P3-1 | Rust 骨架：`model` 四个模块 + 单测 | done |
| P3-2 | `store/config.rs` 原子写 + `store/secret.rs` 钥匙串 | done |
| P3-3 | `git/exec.rs` 统一执行器（超时 / stderr / 不经 shell） | done |
| P3-4 | `git/config.rs` 写入与回滚 + 隔离性集成测试 | done |
| P3-5 | `ui` 三栏骨架对齐 demo（平台·身份树 / 项目 / 详情 / 终端） | done |
| P3-6 | 三平台构建与打包、CI | todo |

---

## 已完成

| 日期 | 内容 |
|---|---|
| — | demo v1–v5 迭代：三栏布局、git 树、身份模型修正、克隆弹窗 |
| — | `git/file.rs`：文件读写、目录浏览、blame 解析、README 定位（越界路径拒绝） |
| — | `git/clone.rs`：地址校验、目录名推导、真实克隆 + 身份落实（失败清理半成品） |
| — | `model/highlight.rs`：Rust/Java/JS/Python/Shell/TOML/JSON/XML/Markdown 着色 + 括号引号诊断 |
| — | 界面：README tab 读本地文件、编辑器 tab（行号 + blame + 高亮 + 诊断 + 保存）、克隆弹窗 |
| — | demo v7：克隆目标路径实时预览 + 浏览入口 |
| — | 建立项目骨架与 `AGENTS.md` |
| — | git 树：提交/父提交/refs 解析 + 泳道布局纯函数 + 界面绘制 |
| — | 工作区状态：变更文件（含重命名原路径）、分支、ahead/behind |
| — | 集成测试：真实仓库构造分支与合并，验证提交图与变更解析 |
| — | diff 解析：unified diff → 上下/左右两种视图，含重命名、二进制、行号 |
| — | 扫描本地仓库：递归发现（跳过噪音目录、不深入已发现仓库）、推导平台 |
| — | 分支与标签：列表/新建/删除/重命名/检出，分支名前置校验 |
| — | 写操作：暂存、提交（空信息拦截）、拉取、推送、贮藏、合并、冲突检测 |
| — | 界面：diff tab（左右/上下切换）、分支操作栏、提交输入、顶栏扫描 |
| — | 泳道图 gitgraph/GitLens 化：整幅 SVG + 父子边只画一次（垂直切线 S 弯）、已合并/未合并分支不共用泳道（保留期 + 分叉点避让），`model/graph.rs` 输出边列表并补回归单测 |
| — | 导入本机凭据：`store/credscan.rs` 只读扫描（钥匙串 / ~/.git-credentials / gh CLI / ~/.ssh）→ 弹窗勾选 → 密文直写钥匙串；未绑定身份可只读浏览 |
| — | 凭据注入：`git/credentials.rs` 经 stdin 把令牌/密码交给系统凭据助手（`git credential approve`），切换与克隆前自动执行，密文不进配置/日志/回显；密码认证支持独立登录用户名（`http_username`），SSH 私钥口令独立钥匙串条目；集成测试断言响应与配置不含密文原文 |
