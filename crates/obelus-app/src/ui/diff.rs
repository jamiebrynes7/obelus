use gpui_kit::component::ActiveTheme;
use gpui_kit::component::diff::{Diff, DiffState};
use gpui_kit::{
    AnyElement, App, Entity, IntoElement, ParentElement, Role, SharedString, Styled,
    TestSupportExt, div, prelude::*,
};

pub fn diff(state: &Entity<DiffState>) -> AnyElement {
    Diff::new(state).size_full().into_any_element()
}

pub fn unparsed_patch(source: &SharedString, error: &SharedString, cx: &App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .child(parse_error_banner(error, cx))
        .child(raw_patch(source, cx))
        .into_any_element()
}

fn parse_error_banner(error: &SharedString, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    div()
        .id("patch-parse-error")
        .role(Role::Alert)
        .test_support()
        .aria_label(error.clone())
        .flex()
        .flex_col()
        .gap_1()
        .m_6()
        .mb_0()
        .p_3()
        .rounded_md()
        .border_1()
        .border_color(theme.warning)
        .bg(theme.warning.opacity(0.1))
        .child(
            div()
                .text_sm()
                .child("This patch could not be read as a diff, so it is shown as plain text."),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(error.clone()),
        )
}

fn raw_patch(source: &SharedString, cx: &App) -> impl IntoElement + use<> {
    div()
        .id("raw-patch")
        .test_support()
        .overflow_x_scroll()
        .p_6()
        .font_family(cx.theme().mono_font_family.clone())
        .text_sm()
        .whitespace_nowrap()
        .children(
            source
                .lines()
                .map(|line| div().child(SharedString::from(line.to_owned()))),
        )
}
