use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, Div, ElementId, IntoElement, ParentElement, Role, SharedString, Styled,
    TestSupportExt, div, prelude::*,
};

use crate::theme::roles;

pub const LOCATION_ID: &str = "annotation-location";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    Card,
    Host,
}

pub fn recorded_annotation(
    id: impl Into<ElementId>,
    location: Option<SharedString>,
    comment: &str,
    frame: Frame,
    cx: &App,
) -> AnyElement {
    finished_annotation(id, location, comment, None, frame, cx)
}

pub fn finished_annotation(
    id: impl Into<ElementId>,
    location: Option<SharedString>,
    comment: &str,
    actions: Option<AnyElement>,
    frame: Frame,
    cx: &App,
) -> AnyElement {
    let comment = SharedString::from(comment.to_owned());
    let theme = cx.theme();
    let roles = roles(cx);
    div()
        .id(id)
        .role(Role::Note)
        .test_support()
        .aria_label(comment.clone())
        .flex()
        .flex_col()
        .gap_1()
        .p_2()
        .when(frame == Frame::Card, |card| {
            card.rounded_md()
                .border_1()
                .border_color(theme.border)
                .bg(roles.card.hsla())
                .text_color(roles.card_foreground.hsla())
        })
        .map(|card| match (location, actions) {
            (Some(location), actions) => card
                .child(location_row(location, actions, cx))
                .child(comment_text(comment)),
            (None, Some(actions)) => card.child(
                div()
                    .flex()
                    .items_start()
                    .gap_2()
                    .child(comment_text(comment).flex_1())
                    .child(level_with_first_line(actions)),
            ),
            (None, None) => card.child(comment_text(comment)),
        })
        .into_any_element()
}

fn location_row(location: SharedString, actions: Option<AnyElement>, cx: &App) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x_2()
        .child(
            div()
                .id(LOCATION_ID)
                .test_support()
                .aria_label(location.clone())
                .min_w_0()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(location),
        )
        .children(actions)
        .into_any_element()
}

fn comment_text(comment: SharedString) -> Div {
    div().min_w_0().text_sm().child(comment)
}

fn level_with_first_line(actions: AnyElement) -> Div {
    div().pt_0p5().child(actions)
}
