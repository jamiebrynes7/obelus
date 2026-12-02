use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, Hsla, IntoElement, ParentElement, Role, SharedString,
    Styled, TestSupportExt, div, prelude::*,
};
use jiff::tz::TimeZone;
use obelus_protocol::{Decision, Verdict};

pub fn verdict_label(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Approved => "Approved",
        Verdict::ChangesRequested => "Changes requested",
        Verdict::Dismissed => "Dismissed",
    }
}

pub fn verdict_color(verdict: Verdict, cx: &App) -> Hsla {
    let theme = cx.theme();
    match verdict {
        Verdict::Approved => theme.success,
        Verdict::ChangesRequested => theme.warning,
        Verdict::Dismissed => theme.muted_foreground,
    }
}

pub fn recorded_decision(decision: &Decision, cx: &App) -> AnyElement {
    let theme = cx.theme();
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
        .gap_2()
        .p_3()
        .border_t_1()
        .border_color(theme.border)
        .bg(theme.background)
        .child(
            div()
                .flex()
                .items_baseline()
                .gap_2()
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
                        .text_color(theme.muted_foreground)
                        .child(format!("Decided {decided_at}")),
                ),
        )
        .child(overall_comment(decision.ruling.comment.as_deref(), cx))
        .into_any_element()
}

fn overall_comment(comment: Option<&str>, cx: &App) -> AnyElement {
    let Some(comment) = comment else {
        return div()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child("No overall comment")
            .into_any_element();
    };
    let comment = SharedString::from(comment.to_owned());
    div()
        .id("recorded-decision-comment")
        .test_support()
        .aria_label(comment.clone())
        .text_sm()
        .child(comment)
        .into_any_element()
}

pub fn recorded_annotation(
    id: impl Into<ElementId>,
    description: SharedString,
    comment: &str,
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
        .child(
            div()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(description),
        )
        .child(div().text_sm().child(comment))
        .into_any_element()
}
