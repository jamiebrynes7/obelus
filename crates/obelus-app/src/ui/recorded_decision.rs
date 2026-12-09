use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, Role, SharedString, Styled,
    TestSupportExt, div, prelude::*,
};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use obelus_protocol::Decision;

use crate::ui::session_labels::relative_day;
use crate::ui::verdict::{verdict_color, verdict_label};

pub fn recorded_verdict(decision: &Decision, cx: &App) -> AnyElement {
    let verdict = decision.ruling.verdict;
    let decided_at = relative_day(decision.decided_at, Timestamp::now(), &TimeZone::system());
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
                .child(decided_at),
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
