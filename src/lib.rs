//! GitSwitch 库入口。
//!
//! 模块依赖方向（单向，禁止反向）：
//!
//! ```text
//! ui → git → model ← store
//! ```
//!
//! - [`model`]：纯数据与业务规则，**零 IO**，可单元测试。
//! - [`store`]：持久化（配置文件、系统钥匙串）。
//! - [`git`]：**唯一**允许执行 git 命令的地方。
//! - [`bridge`]：页面（`ui/`）发来的 IPC 命令，落到 `git` / `store` 之上；
//!   界面本体是 HTML/CSS/JS，随二进制内嵌。
pub mod bridge;
pub mod git;
pub mod model;
pub mod store;
