use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::{AnyWindowHandle, TestAppContext};
use obelus_protocol::{Home, SessionId, SessionUrl};

use crate::Config;

pub const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);

pub fn test_config(home: Home, user_home: Option<PathBuf>) -> Config {
    Config {
        home,
        user_home,
        reconnect_interval: RECONNECT_INTERVAL,
    }
}

pub fn start_app(home: Home, cx: &mut TestAppContext) -> AnyWindowHandle {
    start_app_for_user(home, None, cx)
}

pub fn start_app_for_user(
    home: Home,
    user_home: Option<PathBuf>,
    cx: &mut TestAppContext,
) -> AnyWindowHandle {
    cx.executor().allow_parking();
    let config = test_config(home, user_home);
    let opening = cx.update(|cx| crate::start(&config, cx)).unwrap();
    cx.foreground_executor().block_test(opening).unwrap()
}

pub fn open_url_of(cx: &mut TestAppContext, id: SessionId) {
    let url = SessionUrl::from(id).to_string();
    let opening = cx.update(|cx| crate::open_session_url(&url, cx)).unwrap();
    cx.foreground_executor().block_test(opening).unwrap();
}
