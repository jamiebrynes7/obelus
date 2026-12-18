use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    App, InteractiveElement, IntoElement, Pixels, SharedString, Styled, TestSupportExt, div, px,
};

pub const UNREAD_LABEL_SUFFIX: &str = ", unread";
pub const READ_MARKER_ID: &str = "read-marker";
pub const UNREAD_MARKER_ID: &str = "unread-marker";
const MARKER_DIAMETER: f32 = 6.;
const MARKER_SPACING: f32 = 6.;
const MARKER_SIZE: Pixels = px(MARKER_DIAMETER);
pub const MARKER_GAP: Pixels = px(MARKER_SPACING);
pub const MARKER_INDENT: Pixels = px(MARKER_DIAMETER + MARKER_SPACING);
const READ_MARKER_OPACITY: f32 = 0.5;

pub fn row_label(title: &str, read: bool) -> SharedString {
    if read {
        SharedString::from(title.to_owned())
    } else {
        SharedString::from(format!("{title}{UNREAD_LABEL_SUFFIX}"))
    }
}

pub fn toggle_action(read: bool) -> &'static str {
    if read {
        "Mark as Unread"
    } else {
        "Mark as Read"
    }
}

pub fn read_marker(read: bool, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let (id, color) = if read {
        (
            READ_MARKER_ID,
            theme.muted_foreground.opacity(READ_MARKER_OPACITY),
        )
    } else {
        (UNREAD_MARKER_ID, theme.blue)
    };
    div()
        .id(id)
        .test_support()
        .flex_none()
        .size(MARKER_SIZE)
        .rounded_full()
        .bg(color)
}
