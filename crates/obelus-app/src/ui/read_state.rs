use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    App, InteractiveElement, IntoElement, Pixels, SharedString, Styled, TestSupportExt, div, px,
};

use crate::queue::read_state::ReadState;

pub const UNREAD_LABEL_SUFFIX: &str = ", unread";
pub const READ_MARKER_ID: &str = "read-marker";
pub const UNREAD_MARKER_ID: &str = "unread-marker";
const MARKER_DIAMETER: f32 = 6.;
const MARKER_SPACING: f32 = 6.;
const MARKER_SIZE: Pixels = px(MARKER_DIAMETER);
pub const MARKER_GAP: Pixels = px(MARKER_SPACING);
pub const MARKER_INDENT: Pixels = px(MARKER_DIAMETER + MARKER_SPACING);
const READ_MARKER_OPACITY: f32 = 0.5;

pub trait ReadStatePresentation {
    fn row_label(self, title: &str) -> SharedString;
    fn toggle_action(self) -> &'static str;
    fn marker(self, cx: &App) -> impl IntoElement + use<Self>;
}

impl ReadStatePresentation for ReadState {
    fn row_label(self, title: &str) -> SharedString {
        match self {
            Self::Read => SharedString::from(title.to_owned()),
            Self::Unread => SharedString::from(format!("{title}{UNREAD_LABEL_SUFFIX}")),
        }
    }

    fn toggle_action(self) -> &'static str {
        match self {
            Self::Read => "Mark as Unread",
            Self::Unread => "Mark as Read",
        }
    }

    fn marker(self, cx: &App) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let (id, color) = match self {
            Self::Read => (
                READ_MARKER_ID,
                theme.muted_foreground.opacity(READ_MARKER_OPACITY),
            ),
            Self::Unread => (UNREAD_MARKER_ID, theme.blue),
        };
        div()
            .id(id)
            .test_support()
            .flex_none()
            .size(MARKER_SIZE)
            .rounded_full()
            .bg(color)
    }
}
