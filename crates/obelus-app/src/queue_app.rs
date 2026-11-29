use std::path::PathBuf;
use std::time::Duration;

use anyhow::anyhow;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Entity, Global, Result, WindowBounds, WindowOptions,
    px, size,
};

use crate::daemon_link::DaemonLink;
use crate::queue_window::QueueWindow;

struct QueueApp {
    link: Entity<DaemonLink>,
    window: Option<AnyWindowHandle>,
}

impl Global for QueueApp {}

pub fn start(socket: PathBuf, retry_after: Duration, cx: &mut App) -> Result<AnyWindowHandle> {
    gpui_kit::init(cx);
    let link = DaemonLink::follow(socket, retry_after, cx)?;
    cx.set_global(QueueApp { link, window: None });
    show_queue_window(cx)
}

pub fn show_queue_window(cx: &mut App) -> Result<AnyWindowHandle> {
    let app = cx
        .try_global::<QueueApp>()
        .ok_or_else(|| anyhow!("the queue window was requested before the app started"))?;
    let link = app.link.clone();
    if let Some(open) = app.window.filter(|window| cx.windows().contains(window)) {
        open.update(cx, |_, window, _| window.activate_window())?;
        return Ok(open);
    }
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(960.), px(640.)),
            cx,
        ))),
        ..WindowOptions::default()
    };
    let (window, _) =
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|cx| QueueWindow::new(link, cx)))?;
    cx.global_mut::<QueueApp>().window = Some(window);
    Ok(window)
}
