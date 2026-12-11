use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, Window};
use obelus_protocol::{SessionId, SessionUrl};

use crate::ui::session_header::SESSION_TITLE_ID;

pub fn open_url_of(cx: &mut TestAppContext, id: SessionId) {
    let url = SessionUrl::of(id).to_string();
    cx.update(|cx| crate::open_session_url(&url, cx)).unwrap();
}

pub fn open_session_title(window: &Window) -> Option<String> {
    window
        .try_find(SESSION_TITLE_ID)
        .and_then(|title| title.label().map(str::to_owned))
}
