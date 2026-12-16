use gpui_kit::{AnyWindowHandle, TestAppContext};
use obelus_protocol::{SessionId, SessionUrl};

use crate::Config;

pub fn start_and_wait_for_window(config: &Config, cx: &mut TestAppContext) -> AnyWindowHandle {
    let opening = cx.update(|cx| crate::start(config, cx)).unwrap();
    cx.foreground_executor().block_test(opening).unwrap()
}

pub fn open_url_of(cx: &mut TestAppContext, id: SessionId) {
    let url = SessionUrl::of(id).to_string();
    let opening = cx.update(|cx| crate::open_session_url(&url, cx)).unwrap();
    cx.foreground_executor().block_test(opening).unwrap();
}
