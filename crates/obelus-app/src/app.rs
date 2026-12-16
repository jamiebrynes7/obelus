use std::path::PathBuf;
use std::sync::Arc;

use anyhow::anyhow;
use futures::FutureExt;
use futures::future::Shared;
use gpui_kit::component::ThemeMode;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Entity, Global, Result, Subscription, Task, Window,
    WindowBounds, WindowId, WindowOptions, px, size,
};
use obelus_diff::RowDrawing;
use obelus_protocol::SessionUrl;

use crate::app_menu::{
    self, CloseWindow, Hide, HideOthers, Minimize, Quit, ShowAll, SwitchCodeRows,
    UseDarkAppearance, UseDefaultAppearance, UseLightAppearance, UseSystemAppearance,
};
use crate::appearance::{Appearance, SystemAppearance};
use crate::config::Config;
use crate::daemon::Link;
use crate::dock::{self, AppKitDock};
use crate::queue::SessionQueue;
use crate::settings::{self, Settings};
use crate::theme;
use crate::ui::{self, QueueWindow, unified_title_bar};

struct ObelusApp {
    link: Entity<Link>,
    queue: Entity<SessionQueue>,
    user_home: Option<PathBuf>,
    window: QueueWindowSlot,
    system_appearance: SystemAppearance,
    applies_settings: Option<Subscription>,
    forgets_closed_window: Option<Subscription>,
    dock_follows_pending_count: Option<Subscription>,
}

impl Global for ObelusApp {}

#[derive(Clone)]
struct ShownQueueWindow {
    handle: AnyWindowHandle,
    view: Entity<QueueWindow>,
}

type OpeningQueueWindow = Shared<Task<Result<ShownQueueWindow, Arc<anyhow::Error>>>>;

enum QueueWindowSlot {
    Closed,
    Opening(OpeningQueueWindow),
    Open(ShownQueueWindow),
}

pub fn start(config: &Config, cx: &mut App) -> Result<Task<Result<AnyWindowHandle>>> {
    gpui_kit::init(cx);
    obelus_diff::init(cx);
    ui::bind_keys(cx);
    app_menu::bind_keys(cx);
    theme::install(cx)?;
    cx.set_global(Settings::load(&config.home));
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
        window: QueueWindowSlot::Closed,
        system_appearance: SystemAppearance::on_this_thread(),
        applies_settings: None,
        forgets_closed_window: None,
        dock_follows_pending_count: None,
    });
    handle_app_menu_actions(cx);
    let applies_settings = cx.observe_global::<Settings>(apply_settings);
    cx.global_mut::<ObelusApp>().applies_settings = Some(applies_settings);
    let forgets_closed_window = cx.on_window_closed(forget_closed_queue_window);
    cx.global_mut::<ObelusApp>().forgets_closed_window = Some(forgets_closed_window);
    show_app_menus(cx);
    Ok(show_queue_window(cx))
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

fn handle_app_menu_actions(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|_: &Minimize, cx| update_active_window(cx, |window| window.minimize_window()));
    cx.on_action(|_: &CloseWindow, cx| update_active_window(cx, |window| window.remove_window()));
    cx.on_action(|_: &SwitchCodeRows, cx| RowDrawing::toggle(cx));
    cx.on_action(|_: &UseDefaultAppearance, cx| settings::reset::<Appearance>(cx));
    cx.on_action(|_: &UseSystemAppearance, cx| settings::set::<Appearance>(Appearance::System, cx));
    cx.on_action(|_: &UseLightAppearance, cx| {
        settings::set::<Appearance>(Appearance::Fixed(ThemeMode::Light), cx)
    });
    cx.on_action(|_: &UseDarkAppearance, cx| {
        settings::set::<Appearance>(Appearance::Fixed(ThemeMode::Dark), cx)
    });
}

fn update_active_window(cx: &mut App, update: impl FnOnce(&mut Window)) {
    let Some(active) = cx.active_window() else {
        return;
    };
    if let Err(error) = active.update(cx, |_, window, _| update(window)) {
        tracing::warn!(%error, "the active window closed before a menu action reached it");
    }
}

fn show_app_menus(cx: &mut App) {
    cx.set_menus(app_menu::menus(cx.global::<Settings>()));
}

fn apply_settings(cx: &mut App) {
    show_app_menus(cx);
    match_theme_to_appearance(cx);
    cx.refresh_windows();
}

fn match_theme_to_appearance(cx: &mut App) {
    let appearance = settings::get::<Appearance>(cx);
    let mode = cx
        .global::<ObelusApp>()
        .system_appearance
        .theme_mode_of(appearance);
    theme::change_mode(mode, cx);
}

pub fn show_queue_window(cx: &mut App) -> Task<Result<AnyWindowHandle>> {
    let showing = show_window(cx);
    cx.spawn(async move |_| Ok(showing.await?.handle))
}

pub fn open_session_url(url: &str, cx: &mut App) -> Result<Task<Result<()>>> {
    let url: SessionUrl = url.parse()?;
    let showing = show_window(cx);
    Ok(cx.spawn(async move |cx| {
        let shown = showing.await?;
        cx.update(|cx| {
            shown
                .view
                .update(cx, |view, cx| view.open(url.session().clone(), cx))
        });
        Ok(())
    }))
}

fn show_window(cx: &mut App) -> Task<Result<ShownQueueWindow>> {
    let Some(app) = cx.try_global::<ObelusApp>() else {
        return Task::ready(Err(anyhow!(
            "the queue window was requested before the app started"
        )));
    };
    let opening = match &app.window {
        QueueWindowSlot::Open(shown) => {
            let shown = shown.clone();
            return Task::ready(
                shown
                    .handle
                    .update(cx, |_, window, _| window.activate_window())
                    .map(|()| shown),
            );
        }
        QueueWindowSlot::Opening(opening) => opening.clone(),
        QueueWindowSlot::Closed => open_window(cx),
    };
    cx.spawn(async move |_| opening.await.map_err(|error| anyhow!("{error:#}")))
}

fn forget_closed_queue_window(cx: &mut App, closed: WindowId) {
    let slot = &mut cx.global_mut::<ObelusApp>().window;
    if matches!(slot, QueueWindowSlot::Open(shown) if shown.handle.window_id() == closed) {
        *slot = QueueWindowSlot::Closed;
    }
}

fn open_window(cx: &mut App) -> OpeningQueueWindow {
    let app = cx.global::<ObelusApp>();
    let link = app.link.clone();
    let queue = app.queue.clone();
    let user_home = app.user_home.clone();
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
    let opened = gpui_kit::open_window(options, cx, |window, cx| {
        match_theme_to_appearance(cx);
        window
            .observe_window_appearance(|_, cx| match_theme_to_appearance(cx))
            .detach();
        cx.new(|cx| QueueWindow::new(link, queue, user_home, window, cx))
    });
    let opening = cx
        .spawn(async move |cx| {
            let opened = opened.await;
            cx.update(|cx| {
                let shown = opened.and_then(|(handle, view)| {
                    if cx.windows().contains(&handle) {
                        Ok(ShownQueueWindow { handle, view })
                    } else {
                        Err(anyhow!(
                            "the queue window closed before it finished opening"
                        ))
                    }
                });
                cx.global_mut::<ObelusApp>().window = match &shown {
                    Ok(shown) => QueueWindowSlot::Open(shown.clone()),
                    Err(_) => QueueWindowSlot::Closed,
                };
                shown
            })
            .map_err(Arc::new)
        })
        .shared();
    cx.global_mut::<ObelusApp>().window = QueueWindowSlot::Opening(opening.clone());
    opening
}
