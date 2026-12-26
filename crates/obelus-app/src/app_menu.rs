use gpui_kit::component::ThemeMode;
use gpui_kit::{Action, App, KeyBinding, Menu, MenuItem, Window, actions};

use crate::appearance::Appearance;
use crate::settings::Settings;

actions!(
    obelus,
    [
        Hide,
        HideOthers,
        ShowAll,
        Quit,
        Minimize,
        CloseWindow,
        UseDefaultAppearance,
        UseSystemAppearance,
        UseLightAppearance,
        UseDarkAppearance
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("alt-cmd-h", HideOthers, None),
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-m", Minimize, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
    ]);
}

pub fn handle_actions(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|_: &Minimize, cx| update_active_window(cx, |window| window.minimize_window()));
    cx.on_action(|_: &CloseWindow, cx| update_active_window(cx, |window| window.remove_window()));
    cx.on_action(|_: &UseDefaultAppearance, cx| Settings::clear_choice::<Appearance>(cx));
    cx.on_action(|_: &UseSystemAppearance, cx| {
        Settings::choose::<Appearance>(Appearance::System, cx)
    });
    cx.on_action(|_: &UseLightAppearance, cx| {
        Settings::choose::<Appearance>(Appearance::Fixed(ThemeMode::Light), cx)
    });
    cx.on_action(|_: &UseDarkAppearance, cx| {
        Settings::choose::<Appearance>(Appearance::Fixed(ThemeMode::Dark), cx)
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

pub fn menus(settings: &Settings) -> Vec<Menu> {
    let configured = settings.configured::<Appearance>();
    let preferred = settings.chosen::<Appearance>();
    let appearance = Menu::new("Appearance").items([
        MenuItem::action(
            format!("Use Default ({})", configured.label()),
            UseDefaultAppearance,
        )
        .checked(preferred.is_none()),
        MenuItem::separator(),
        preferred_item(Appearance::System, UseSystemAppearance, preferred),
        preferred_item(
            Appearance::Fixed(ThemeMode::Light),
            UseLightAppearance,
            preferred,
        ),
        preferred_item(
            Appearance::Fixed(ThemeMode::Dark),
            UseDarkAppearance,
            preferred,
        ),
    ]);
    vec![
        Menu::new("Obelus").items([
            MenuItem::action("Hide Obelus", Hide),
            MenuItem::action("Hide Others", HideOthers),
            MenuItem::action("Show All", ShowAll),
            MenuItem::separator(),
            MenuItem::action("Quit Obelus", Quit),
        ]),
        Menu::new("View").items([MenuItem::submenu(appearance)]),
        Menu::new("Window").items([
            MenuItem::action("Minimize", Minimize),
            MenuItem::action("Close Window", CloseWindow),
        ]),
    ]
}

fn preferred_item(
    appearance: Appearance,
    action: impl Action,
    preferred: Option<Appearance>,
) -> MenuItem {
    MenuItem::action(appearance.label(), action).checked(preferred == Some(appearance))
}
