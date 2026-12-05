use std::time::Duration;

use gpui_kit::TestAppContext;
use gpui_kit::component::{ActiveTheme, ThemeMode};
use obelus_app::{Appearance, Config};
use obelusd::test_support::TestDaemon;

#[gpui_kit::test]
fn a_dark_appearance_opens_the_queue_window_in_the_dark_theme(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    cx.executor().allow_parking();
    let config = Config {
        home: daemon.home(),
        user_home: None,
        reconnect_interval: Duration::from_millis(20),
        appearance: Appearance::Fixed(ThemeMode::Dark),
    };

    cx.update(|cx| obelus_app::start(&config, cx)).unwrap();

    assert_eq!(cx.update(|cx| cx.theme().mode), ThemeMode::Dark);
}
