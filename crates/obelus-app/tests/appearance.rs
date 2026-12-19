use std::fs;

use gpui_kit::component::{ActiveTheme, ThemeMode};
use gpui_kit::{Action, AnyWindowHandle, AppContext, Keystroke, OwnedMenuItem, TestAppContext};
use obelus_app::test_support::start_app;
use obelus_protocol::Home;
use obelusd::test_support::TestDaemon;

fn start_app_with_configured_appearance(
    home: Home,
    configured_appearance: Option<&str>,
    cx: &mut TestAppContext,
) -> AnyWindowHandle {
    if let Some(appearance) = configured_appearance {
        let settings = format!(r#"{{"appearance": "{appearance}"}}"#);
        fs::write(home.config_file(), settings).unwrap();
    }
    start_app(home, cx)
}

fn theme_mode(cx: &mut TestAppContext) -> ThemeMode {
    cx.update(|cx| cx.theme().mode)
}

fn menu_items(menu: &str, cx: &mut TestAppContext) -> Vec<OwnedMenuItem> {
    let menus = cx
        .update(|cx| cx.get_menus())
        .expect("the app sets its menus");
    menus
        .into_iter()
        .find(|candidate| candidate.name == menu)
        .unwrap_or_else(|| panic!("there is no {menu} menu"))
        .items
}

fn actions_of(items: Vec<OwnedMenuItem>) -> Vec<(String, Box<dyn Action>, bool)> {
    items
        .into_iter()
        .filter_map(|item| match item {
            OwnedMenuItem::Action {
                name,
                action,
                checked,
                ..
            } => Some((name, action, checked)),
            _ => None,
        })
        .collect()
}

fn appearance_items(cx: &mut TestAppContext) -> Vec<(String, Box<dyn Action>, bool)> {
    let appearance = menu_items("View", cx)
        .into_iter()
        .find_map(|item| match item {
            OwnedMenuItem::Submenu(menu) if menu.name == "Appearance" => Some(menu),
            _ => None,
        })
        .expect("the View menu has an Appearance submenu");
    actions_of(appearance.items)
}

fn checked_appearance(cx: &mut TestAppContext) -> Vec<String> {
    appearance_items(cx)
        .into_iter()
        .filter(|(_, _, checked)| *checked)
        .map(|(name, _, _)| name)
        .collect()
}

fn choose_appearance(name: &str, cx: &mut TestAppContext) {
    let (_, action, _) = appearance_items(cx)
        .into_iter()
        .find(|(item, _, _)| item == name)
        .unwrap_or_else(|| panic!("the Appearance menu has no {name} item"));
    cx.update(|cx| cx.dispatch_action(action.as_ref()));
    cx.run_until_parked();
}

fn preferences(home: &Home) -> String {
    fs::read_to_string(home.preferences_file()).unwrap()
}

#[gpui_kit::test]
fn a_dark_appearance_opens_the_queue_window_in_the_dark_theme(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();

    start_app_with_configured_appearance(daemon.home(), Some("dark"), cx);

    assert_eq!(theme_mode(cx), ThemeMode::Dark);
}

#[gpui_kit::test]
fn without_a_preference_the_configured_appearance_is_the_checked_default(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();

    start_app_with_configured_appearance(daemon.home(), Some("light"), cx);

    assert_eq!(theme_mode(cx), ThemeMode::Light);
    assert_eq!(checked_appearance(cx), ["Use Default (Light)"]);
}

#[gpui_kit::test]
fn choosing_an_appearance_switches_the_theme_and_saves_it_as_a_preference(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    start_app_with_configured_appearance(daemon.home(), Some("light"), cx);

    choose_appearance("Dark", cx);

    assert_eq!(theme_mode(cx), ThemeMode::Dark);
    assert_eq!(checked_appearance(cx), ["Dark"]);
    assert_eq!(preferences(&daemon.home()), r#"{"appearance":"dark"}"#);
}

#[gpui_kit::test]
fn a_saved_preference_wins_over_the_configured_appearance_at_launch(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    fs::write(daemon.home().preferences_file(), r#"{"appearance":"dark"}"#).unwrap();

    start_app_with_configured_appearance(daemon.home(), Some("light"), cx);

    assert_eq!(theme_mode(cx), ThemeMode::Dark);
    assert_eq!(checked_appearance(cx), ["Dark"]);
}

#[gpui_kit::test]
fn using_the_default_drops_the_preference_and_returns_to_the_configured_appearance(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    start_app_with_configured_appearance(daemon.home(), Some("light"), cx);
    choose_appearance("Dark", cx);

    choose_appearance("Use Default (Light)", cx);

    assert_eq!(theme_mode(cx), ThemeMode::Light);
    assert_eq!(checked_appearance(cx), ["Use Default (Light)"]);
    assert_eq!(preferences(&daemon.home()), "{}");
}

#[gpui_kit::test]
fn choosing_light_over_a_dark_default_switches_to_the_light_theme(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    start_app_with_configured_appearance(daemon.home(), Some("dark"), cx);

    choose_appearance("Light", cx);

    assert_eq!(theme_mode(cx), ThemeMode::Light);
    assert_eq!(checked_appearance(cx), ["Light"]);
    assert_eq!(preferences(&daemon.home()), r#"{"appearance":"light"}"#);
}

#[gpui_kit::test]
fn choosing_an_appearance_leaves_the_config_file_untouched(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let config = r#"{"appearance": "light"}"#;
    fs::write(daemon.home().config_file(), config).unwrap();
    start_app_with_configured_appearance(daemon.home(), None, cx);

    choose_appearance("Dark", cx);
    choose_appearance("Use Default (Light)", cx);

    assert_eq!(
        fs::read_to_string(daemon.home().config_file()).unwrap(),
        config
    );
}

#[gpui_kit::test]
fn a_malformed_preferences_file_still_opens_in_the_configured_appearance(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    fs::write(daemon.home().preferences_file(), "not json").unwrap();

    start_app_with_configured_appearance(daemon.home(), Some("dark"), cx);

    assert_eq!(theme_mode(cx), ThemeMode::Dark);
    assert_eq!(checked_appearance(cx), ["Use Default (Dark)"]);
}

#[gpui_kit::test]
fn quit_obelus_is_in_the_app_menu_and_bound_to_command_q(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = start_app_with_configured_appearance(daemon.home(), Some("light"), cx);

    let (_, quit, _) = actions_of(menu_items("Obelus", cx))
        .into_iter()
        .find(|(name, _, _)| name == "Quit Obelus")
        .expect("the app menu has a Quit Obelus item");
    let command_q = [Keystroke::parse("cmd-q").unwrap()];
    let bound_to_command_q = cx
        .update_window(window, |_, window, _| {
            window
                .bindings_for_action(quit.as_ref())
                .iter()
                .any(|binding| binding.match_keystrokes(&command_q) == Some(false))
        })
        .unwrap();

    assert!(bound_to_command_q);
}

#[gpui_kit::test]
fn without_any_settings_the_default_follows_the_system(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();

    start_app_with_configured_appearance(daemon.home(), None, cx);

    assert_eq!(checked_appearance(cx), ["Use Default (System)"]);
}

#[gpui_kit::test]
fn choosing_system_over_a_dark_default_saves_it_as_a_preference(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    start_app_with_configured_appearance(daemon.home(), Some("dark"), cx);

    choose_appearance("System", cx);

    assert_eq!(checked_appearance(cx), ["System"]);
    assert_eq!(preferences(&daemon.home()), r#"{"appearance":"system"}"#);
}
