use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, Role, SharedString, Styled, TestSupportExt, div,
    prelude::*,
};

use crate::ui::notice;

const CONNECTING: &str = "Connecting to obelusd…";
const UNREACHABLE: &str = "obelusd is not reachable. Retrying…";

pub fn sidebar_connecting(cx: &App) -> AnyElement {
    notice::notice("connecting", CONNECTING, cx)
}

pub fn sidebar_disconnected(reason: &str, cx: &App) -> AnyElement {
    div()
        .id("disconnected")
        .role(Role::Alert)
        .test_support()
        .aria_label(unreachable_label(reason))
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .child(div().text_sm().child(UNREACHABLE))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(SharedString::from(reason.to_owned())),
        )
        .into_any_element()
}

pub fn main_pane_connecting() -> AnyElement {
    notice::centred(
        div()
            .id("connecting")
            .role(Role::Status)
            .test_support()
            .aria_label(CONNECTING)
            .text_lg()
            .child(CONNECTING),
    )
}

pub fn main_pane_disconnected(reason: &str, cx: &App) -> AnyElement {
    notice::centred(
        div()
            .id("disconnected")
            .role(Role::Alert)
            .test_support()
            .aria_label(unreachable_label(reason))
            .flex()
            .flex_col()
            .items_center()
            .child(div().text_lg().child(UNREACHABLE))
            .child(
                div()
                    .mt_1()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(SharedString::from(reason.to_owned())),
            ),
    )
}

fn unreachable_label(reason: &str) -> String {
    format!("{UNREACHABLE} {reason}")
}
