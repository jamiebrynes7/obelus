use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, Role, SharedString, Styled, TestSupportExt, div,
    prelude::*,
};

use crate::content::{OpenSession, SessionContent};
use crate::ui::{markdown, notice};

pub fn content_pane(open_session: &OpenSession, cx: &App) -> impl IntoElement + use<> {
    let contents = match open_session {
        OpenSession::Nothing => {
            notice::notice("no-open-session", "Select a session to read it", cx)
        }
        OpenSession::Loading { .. } => notice::notice("loading-session", "Loading…", cx),
        OpenSession::Unavailable { reason, .. } => unavailable(reason, cx),
        OpenSession::Showing { content, .. } => session_content(content, cx),
    };
    div()
        .id("content")
        .flex_1()
        .h_full()
        .overflow_y_scroll()
        .child(contents)
}

fn session_content(content: &SessionContent, cx: &App) -> AnyElement {
    match content {
        SessionContent::Annotate(doc) => markdown::markdown_doc(doc),
        SessionContent::Review { patch } => raw_patch(patch, cx),
    }
}

fn raw_patch(patch: &str, cx: &App) -> AnyElement {
    div()
        .id("raw-patch")
        .test_support()
        .p_6()
        .font_family(cx.theme().mono_font_family.clone())
        .text_sm()
        .whitespace_nowrap()
        .children(
            patch
                .lines()
                .map(|line| div().child(SharedString::from(line.to_owned()))),
        )
        .into_any_element()
}

fn unavailable(reason: &str, cx: &App) -> AnyElement {
    let reason = SharedString::from(reason.to_owned());
    div()
        .id("session-unavailable")
        .role(Role::Alert)
        .test_support()
        .aria_label(reason.clone())
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .child(div().text_sm().child("This session could not be loaded."))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(reason),
        )
        .into_any_element()
}
