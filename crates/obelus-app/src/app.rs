use anyhow::anyhow;
use gpui_kit::component::{Colorize, Theme};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Entity, Global, Result, Subscription, Window,
    WindowBounds, WindowOptions, px, size,
};

use crate::appearance::AppearanceSource;
use crate::config::Config;
use crate::daemon::Link;
use crate::dock::{self, AppKitDock};
use crate::queue::SessionQueue;
use crate::ui::QueueWindow;

const BODY_FONT_SIZE: gpui_kit::Pixels = px(14.);

struct ObelusApp {
    link: Entity<Link>,
    queue: Entity<SessionQueue>,
    window: Option<AnyWindowHandle>,
    appearance: AppearanceSource,
    dock_follows_pending_count: Option<Subscription>,
}

impl Global for ObelusApp {}

pub fn start(config: &Config, cx: &mut App) -> Result<AnyWindowHandle> {
    gpui_kit::init(cx);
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

fn match_theme_to_appearance(window: &mut Window, cx: &mut App) {
    let mode = cx.global::<ObelusApp>().appearance.theme_mode();
    Theme::change(mode, Some(window), cx);
    Theme::update(cx, |theme| {
        theme.font_size = BODY_FONT_SIZE;
        fill_success_and_danger_buttons_in_light_mode(theme);
    });
}

fn fill_success_and_danger_buttons_in_light_mode(theme: &mut Theme) {
    if theme.is_dark() {
        return;
    }
    let success = theme.success.darken(0.35);
    theme.button_success = success;
    theme.button_success_hover = success.darken(0.15);
    theme.button_success_active = success.darken(0.3);
    theme.button_success_foreground = theme.success_foreground;
    let danger = theme.danger.darken(0.2);
    theme.button_danger = danger;
    theme.button_danger_hover = danger.darken(0.15);
    theme.button_danger_active = danger.darken(0.3);
    theme.button_danger_foreground = theme.danger_foreground;
}

pub fn show_queue_window(cx: &mut App) -> Result<AnyWindowHandle> {
    let app = cx
        .try_global::<ObelusApp>()
        .ok_or_else(|| anyhow!("the queue window was requested before the app started"))?;
    let link = app.link.clone();
    let queue = app.queue.clone();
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
    let (window, _) = gpui_kit::open_window(options, cx, |window, cx| {
        match_theme_to_appearance(window, cx);
        window
            .observe_window_appearance(match_theme_to_appearance)
            .detach();
        cx.new(|cx| QueueWindow::new(link, queue, cx))
    })?;
    cx.global_mut::<ObelusApp>().window = Some(window);
    Ok(window)
}
