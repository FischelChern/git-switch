//! GitSwitch 程序入口。
//!
//! 做四件事：建窗口、把 `ui/` 内嵌资源挂到自定义协议上、把页面发来的 IPC
//! 请求交给后台线程里的 [`git_switch::bridge`]、处理窗口自身的动作（拖动 / 最小化 / 关闭）。
//!
//! 窗口**不使用系统标题栏**：macOS 用透明标题栏 + 全尺寸内容视图 + 原生毛玻璃
//! （NSVisualEffectView），红绿灯对齐到页面顶栏中线；Windows / Linux 用无边框窗口
//! + 页面自绘的窗口按钮。页面顶栏即标题栏。

mod assets;

use std::sync::Arc;
use std::sync::mpsc;

use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Window, WindowBuilder};
use wry::WebViewBuilder;
use wry::http::Request;

/// 页面入口地址（自定义协议，离线可用，不占端口）。
const PAGE_URL: &str = "gitswitch://localhost/index.html";
/// 自定义协议名。
const SCHEME: &str = "gitswitch";
/// IPC 工作线程名，便于在调试器里辨认。
const WORKER_NAME: &str = "gitswitch-ipc";

/// 事件循环里的自定义消息。
enum Msg {
    /// 在页面里执行一段 JS（IPC 的应答都走这条路）。
    Eval(String),
    /// 关闭窗口（页面自绘的关闭按钮走这条路）。
    Close,
}

/// 一次来自页面的 IPC 请求。
struct Call {
    id: u64,
    cmd: String,
    args: serde_json::Value,
}

/// 页面发来的窗口动作（与业务命令分开：这些必须在主线程同步执行）。
enum UiAction {
    Drag,
    Minimize,
    Maximize,
    Close,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<Msg>::with_user_event().build();
    let window = Arc::new(build_window(&event_loop)?);

    let proxy = event_loop.create_proxy();
    let (tx, rx) = mpsc::channel::<Call>();
    spawn_worker(rx, proxy.clone());

    let ui_window = Arc::clone(&window);
    let ui_proxy = proxy.clone();
    let builder = WebViewBuilder::new()
        .with_custom_protocol(SCHEME.to_string(), |_id, request| {
            assets::respond(request.uri().path())
        })
        .with_ipc_handler(move |request: Request<String>| {
            let body = request.body();
            // 窗口动作由主线程直接执行：拖窗口不能绕到工作线程去
            if let Some(action) = parse_ui_action(body) {
                match action {
                    UiAction::Drag => {
                        if let Err(err) = ui_window.drag_window() {
                            eprintln!("拖动窗口失败：{err}");
                        }
                    }
                    UiAction::Minimize => ui_window.set_minimized(true),
                    UiAction::Maximize => ui_window.set_maximized(!ui_window.is_maximized()),
                    UiAction::Close => {
                        let _ = ui_proxy.send_event(Msg::Close);
                    }
                }
                return;
            }
            if let Some(call) = parse_call(body) {
                // 工作线程已退出时只能丢弃请求；页面会停在加载态，不假装成功
                let _ = tx.send(call);
            }
        })
        .with_url(PAGE_URL);

    // 页面背景要能透出系统毛玻璃，webview 自身必须透明
    #[cfg(target_os = "macos")]
    let builder = builder.with_transparent(true);

    let webview = builder.build(window.as_ref())?;

    #[cfg(target_os = "macos")]
    {
        macos::install_vibrancy(&window);
        macos::align_traffic_lights(&window);
    }

    let ev_window = Arc::clone(&window);
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                // 窗口高度变了，红绿灯要重新对齐到顶栏中线
                #[cfg(target_os = "macos")]
                macos::align_traffic_lights(&ev_window);
            }
            Event::UserEvent(Msg::Close) => *control_flow = ControlFlow::Exit,
            Event::UserEvent(Msg::Eval(js)) => {
                if let Err(err) = webview.evaluate_script(&js) {
                    eprintln!("页面脚本执行失败：{err}");
                }
            }
            _ => {}
        }
    });
}

/// 建窗口：没有系统标题栏，顶栏由页面自己画。
fn build_window(
    event_loop: &tao::event_loop::EventLoop<Msg>,
) -> Result<Window, Box<dyn std::error::Error>> {
    let builder = WindowBuilder::new()
        .with_title("GitSwitch")
        .with_inner_size(LogicalSize::new(1360.0, 860.0))
        .with_min_inner_size(LogicalSize::new(1000.0, 640.0));

    // macOS：保留红绿灯，标题栏透明 + 内容铺满整窗 + 窗口本身透明（毛玻璃靠 AppKit 视图）
    #[cfg(target_os = "macos")]
    let builder = {
        use tao::platform::macos::WindowBuilderExtMacOS;
        builder
            .with_title_hidden(true)
            .with_titlebar_transparent(true)
            .with_fullsize_content_view(true)
            .with_transparent(true)
    };

    // Windows / Linux：无边框，窗口按钮由页面自绘
    #[cfg(not(target_os = "macos"))]
    let builder = builder.with_decorations(false);

    Ok(builder.build(event_loop)?)
}

/// 解析窗口动作：`{"ui":"drag"}` 这类短消息，与业务命令区分开。
fn parse_ui_action(body: &str) -> Option<UiAction> {
    let value: serde_json::Value = serde_json::from_str(body).ok()?;
    match value.get("ui")?.as_str()? {
        "drag" => Some(UiAction::Drag),
        "minimize" => Some(UiAction::Minimize),
        "maximize" => Some(UiAction::Maximize),
        "close" => Some(UiAction::Close),
        _ => None,
    }
}

/// 解析页面发来的 `{id, cmd, args}`；格式不对就丢弃，不中断事件循环。
fn parse_call(body: &str) -> Option<Call> {
    let value: serde_json::Value = serde_json::from_str(body).ok()?;
    let id = value.get("id")?.as_u64()?;
    let cmd = value.get("cmd")?.as_str()?.to_string();
    let args = value
        .get("args")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    Some(Call { id, cmd, args })
}

/// 后台线程：串行执行命令并把结果回注页面。
///
/// 串行是有意的——所有命令都可能碰同一个仓库的 `.git/config`，
/// 并发执行会让「写入 → 回滚」互相干扰。
fn spawn_worker(rx: mpsc::Receiver<Call>, proxy: EventLoopProxy<Msg>) {
    let spawned = std::thread::Builder::new()
        .name(WORKER_NAME.to_string())
        .spawn(move || {
            let trace = std::env::var("GIT_SWITCH_TRACE_IPC").is_ok();
            for call in rx {
                if trace {
                    eprintln!("[ipc] {}", call.cmd);
                }
                let payload = match git_switch::bridge::dispatch(&call.cmd, &call.args) {
                    Ok(data) => serde_json::json!({ "ok": true, "data": data }),
                    Err(err) => serde_json::json!({ "ok": false, "error": err }),
                };
                if trace {
                    let brief = payload.to_string();
                    let shown: String = brief.chars().take(300).collect();
                    eprintln!("[ipc] -> {shown}");
                }
                let js = format!("window.__gsResolve({}, {});", call.id, payload);
                if proxy.send_event(Msg::Eval(js)).is_err() {
                    break;
                }
            }
        });
    if let Err(err) = spawned {
        eprintln!("无法启动 IPC 工作线程：{err}");
    }
}

/// macOS 原生窗口修饰：毛玻璃背景与红绿灯位置。
///
/// 只在主线程调用（AppKit 要求），并且只做外观，不参与任何业务逻辑。
#[cfg(target_os = "macos")]
mod macos {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSAutoresizingMaskOptions, NSView, NSVisualEffectBlendingMode, NSVisualEffectMaterial,
        NSVisualEffectState, NSVisualEffectView, NSWindow, NSWindowButton, NSWindowOrderingMode,
    };
    use tao::platform::macos::WindowExtMacOS;
    use tao::window::Window;

    /// 顶栏高度，必须与 `ui/style.css` 里 `header` 的高度一致。
    pub const HEADER_HEIGHT: f64 = 46.0;

    /// 取窗口对应的 `NSWindow`。
    fn ns_window(window: &Window) -> Option<&NSWindow> {
        let ptr = window.ns_window() as *mut NSWindow;
        if ptr.is_null() {
            return None;
        }
        // SAFETY: 指针来自当前进程的窗口对象，主线程调用期间保持有效
        Some(unsafe { &*ptr })
    }

    /// 在内容视图最底层插入系统毛玻璃视图，页面用半透明背景透出它。
    pub fn install_vibrancy(window: &Window) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let Some(ns) = ns_window(window) else {
            return;
        };
        let Some(content) = ns.contentView() else {
            return;
        };

        let effect = NSVisualEffectView::new(mtm);
        effect.setMaterial(NSVisualEffectMaterial::UnderWindowBackground);
        effect.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        effect.setState(NSVisualEffectState::Active);
        effect.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        effect.setFrame(content.bounds());
        let effect_view: &NSView = &effect;
        content.addSubview_positioned_relativeTo(effect_view, NSWindowOrderingMode::Below, None);

        if trace() {
            eprintln!(
                "[vibrancy] installed, opaque={}, subviews={}",
                ns.isOpaque(),
                content.subviews().len()
            );
        }
    }

    /// 把红绿灯对齐到页面顶栏的垂直中线。
    ///
    /// 系统默认按 28pt 标题栏居中，而我们的顶栏是 46pt，所以必须自己挪；
    /// 窗口尺寸变化后要重新调用（坐标系是整窗，高度会变）。
    pub fn align_traffic_lights(window: &Window) {
        let Some(ns) = ns_window(window) else {
            return;
        };
        let Some(content) = ns.contentView() else {
            return;
        };
        // 红绿灯挂在 contentView 的父视图（theme frame）上，坐标系覆盖整个窗口
        // SAFETY: 只在主线程读父视图，窗口存活期间有效
        let Some(theme) = (unsafe { content.superview() }) else {
            return;
        };
        let height = theme.frame().size.height;
        if !height.is_finite() || height <= 0.0 {
            return;
        }

        let mut moved = 0;
        for which in [
            NSWindowButton::CloseButton,
            NSWindowButton::MiniaturizeButton,
            NSWindowButton::ZoomButton,
        ] {
            let Some(button) = ns.standardWindowButton(which) else {
                continue;
            };
            let mut frame = button.frame();
            let y = height - HEADER_HEIGHT + (HEADER_HEIGHT - frame.size.height) / 2.0;
            // 算出来的位置不可信时宁可不挪，也不能把按钮丢到窗外
            if !y.is_finite() || y < 0.0 || y > height {
                continue;
            }
            frame.origin.y = y;
            button.setFrameOrigin(frame.origin);
            moved += 1;
        }

        if trace() {
            eprintln!("[lights] theme_h={height} moved={moved}");
            eprintln!(
                "[window] visible={} alpha={} frame={:?} number={}",
                ns.isVisible(),
                ns.alphaValue(),
                ns.frame(),
                ns.windowNumber()
            );
        }
    }

    fn trace() -> bool {
        std::env::var("GIT_SWITCH_TRACE_IPC").is_ok()
    }
}
