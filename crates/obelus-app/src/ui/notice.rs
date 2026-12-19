use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, Role, Styled, TestSupportExt, div, prelude::*,
};

pub fn notice(id: &'static str, text: &'static str, cx: &App) -> AnyElement {
    div()
        .id(id)
        .role(Role::Status)
        .test_support()
        .aria_label(text)
        .p_3()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(text)
        .into_any_element()
}

pub fn centred_notice(id: &'static str, text: &'static str, cx: &App) -> AnyElement {
    centred(notice(id, text, cx))
}

pub fn centred(content: impl IntoElement) -> AnyElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(content)
        .into_any_element()
}
