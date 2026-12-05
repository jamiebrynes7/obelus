use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, IntoElement, ParentElement, Role, SharedString, Styled,
    TestSupportExt, div, prelude::*,
};
use jiff::tz::TimeZone;
use obelus_protocol::Decision;

use crate::ui::verdict::{verdict_color, verdict_label};

pub fn recorded_verdict(decision: &Decision, cx: &App) -> AnyElement {
    let verdict = decision.ruling.verdict;
    let decided_at = decision
        .decided_at
        .to_zoned_datetime(TimeZone::system())
        .strftime("%-d %b %Y, %H:%M")
        .to_string();
    div()
        .id("recorded-decision")
        .role(Role::Status)
        .test_support()
        .aria_label(verdict_label(verdict))
        .flex()
        .flex_col()
        .items_end()
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(verdict_color(verdict, cx))
                .child(verdict_label(verdict)),
        )
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(format!("Decided {decided_at}")),
        )
        .into_any_element()
}

pub fn recorded_comment(decision: &Decision) -> Option<AnyElement> {
    let comment = SharedString::from(decision.ruling.comment.clone()?);
    Some(
        div()
            .id("recorded-decision-comment")
            .test_support()
            .aria_label(comment.clone())
            .text_sm()
            .child(comment)
            .into_any_element(),
    )
}

pub fn recorded_annotation(
    id: impl Into<ElementId>,
    location: Option<SharedString>,
    comment: &str,
    cx: &App,
) -> AnyElement {
    finished_annotation(id, location, comment, None, cx)
}

pub fn finished_annotation(
    id: impl Into<ElementId>,
    location: Option<SharedString>,
    comment: &str,
    actions: Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    let comment = SharedString::from(comment.to_owned());
    let theme = cx.theme();
    div()
        .id(id)
        .role(Role::Note)
        .test_support()
        .aria_label(comment.clone())
        .flex()
        .flex_col()
        .gap_1()
        .p_2()
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .bg(theme.muted)
        .map(|card| match location {
            Some(location) => card
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_x_2()
                        .child(
                            div()
                                .min_w_0()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(location),
                        )
                        .children(actions),
                )
                .child(div().text_sm().child(comment)),
            None => card.child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_x_2()
                    .child(div().min_w_0().text_sm().child(comment))
                    .children(actions),
            ),
        })
        .into_any_element()
}
