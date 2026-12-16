use gpui_kit::component::ThemeMode;
use gpui_kit::{Action, App, KeyBinding, Menu, MenuItem, actions};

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
        UseDarkAppearance,
        SwitchCodeRows
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("alt-cmd-h", HideOthers, None),
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-m", Minimize, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
        KeyBinding::new("cmd-shift-d", SwitchCodeRows, None),
    ]);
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
        Menu::new("View").items([
            MenuItem::submenu(appearance),
            MenuItem::action("Switch Old and New Code Rows", SwitchCodeRows),
        ]),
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
