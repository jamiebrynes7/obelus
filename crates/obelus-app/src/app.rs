use std::path::PathBuf;

use anyhow::anyhow;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Entity, Global, Result, Subscription, Window,
    WindowBounds, WindowOptions, px, size,
};
use obelus_protocol::SessionUrl;

use crate::appearance::AppearanceSource;
use crate::config::Config;
use crate::daemon::Link;
use crate::dock::{self, AppKitDock};
use crate::queue::SessionQueue;
use crate::theme;
use crate::ui::{self, QueueWindow, unified_title_bar};

struct ObelusApp {
    link: Entity<Link>,
    queue: Entity<SessionQueue>,
    user_home: Option<PathBuf>,
    window: Option<ShownQueueWindow>,
    appearance: AppearanceSource,
    dock_follows_pending_count: Option<Subscription>,
}

impl Global for ObelusApp {}

#[derive(Clone)]
struct ShownQueueWindow {
    handle: AnyWindowHandle,
    view: Entity<QueueWindow>,
}

pub fn start(config: &Config, cx: &mut App) -> Result<AnyWindowHandle> {
    gpui_kit::init(cx);
    ui::bind_keys(cx);
    theme::install_themes(cx);
    let appearance = AppearanceSource::for_config(config.appearance)?;
    let queue = cx.new(|_| SessionQueue::default());
    let link = Link::follow(
        config.home.socket(),
        config.reconnect_interval,
        queue.clone(),
        cx,
    )?;
    cx.set_global(ObelusApp {
        link,
        queue,
        user_home: config.user_home.clone(),
        window: None,
        appearance,
        dock_follows_pending_count: None,
    });
    show_queue_window(cx)
}

pub fn follow_pending_count_in_dock(cx: &mut App) -> Result<()> {
    let queue = cx
        .try_global::<ObelusApp>()
        .ok_or_else(|| anyhow!("the dock badge was requested before the app started"))?
        .queue
        .clone();
    let dock = AppKitDock::on_main_thread()
        .ok_or_else(|| anyhow!("the dock badge can only be followed from the main thread"))?;
    let following = dock::follow_pending_count(&queue, dock, cx);
    cx.global_mut::<ObelusApp>().dock_follows_pending_count = Some(following);
    Ok(())
}

fn match_theme_to_appearance(_: &mut Window, cx: &mut App) {
    let mode = cx.global::<ObelusApp>().appearance.theme_mode();
    theme::change_mode(mode, cx);
}

pub fn show_queue_window(cx: &mut App) -> Result<AnyWindowHandle> {
    Ok(show_window(cx)?.handle)
}

pub fn open_session_url(url: &str, cx: &mut App) -> Result<()> {
    let url: SessionUrl = url.parse()?;
    let shown = show_window(cx)?;
    shown
        .view
        .update(cx, |view, cx| view.open(url.session().clone(), cx));
    Ok(())
}

fn show_window(cx: &mut App) -> Result<ShownQueueWindow> {
    let app = cx
        .try_global::<ObelusApp>()
        .ok_or_else(|| anyhow!("the queue window was requested before the app started"))?;
    let link = app.link.clone();
    let queue = app.queue.clone();
    let user_home = app.user_home.clone();
    if let Some(open) = app
        .window
        .clone()
        .filter(|shown| cx.windows().contains(&shown.handle))
    {
        open.handle
            .update(cx, |_, window, _| window.activate_window())?;
        return Ok(open);
    }
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1280.), px(800.)),
            cx,
        ))),
        titlebar: Some(unified_title_bar()),
        app_owns_titlebar_drag: true,
        ..WindowOptions::default()
    };
    let (handle, view) = gpui_kit::open_window(options, cx, |window, cx| {
        match_theme_to_appearance(window, cx);
        window
            .observe_window_appearance(match_theme_to_appearance)
            .detach();
        cx.new(|cx| QueueWindow::new(link, queue, user_home, window, cx))
    })?;
    let shown = ShownQueueWindow { handle, view };
    cx.global_mut::<ObelusApp>().window = Some(shown.clone());
    Ok(shown)
}
