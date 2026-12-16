use gpui_kit::Window;
use gpui_kit::test::TestWindowExt;

use crate::ui::session_header::SESSION_TITLE_ID;

pub fn open_session_title(window: &Window) -> Option<String> {
    window
        .try_find(SESSION_TITLE_ID)
        .and_then(|title| title.label().map(str::to_owned))
}
