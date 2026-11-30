use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, Role, SharedString, Styled, TestSupportExt, div,
    prelude::*,
};

use crate::ui::notice;

pub fn connecting(cx: &App) -> AnyElement {
    notice::notice("connecting", "Connecting to obelusd…", cx)
}

pub fn disconnected(reason: &str, cx: &App) -> AnyElement {
    div()
        .id("disconnected")
        .role(Role::Alert)
        .test_support()
        .aria_label(SharedString::from(reason.to_owned()))
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .child(div().text_sm().child("obelusd is not reachable. Retrying…"))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(SharedString::from(reason.to_owned())),
        )
        .into_any_element()
}
