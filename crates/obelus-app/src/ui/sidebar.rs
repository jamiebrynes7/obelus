use std::path::Path;

use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, Role, SharedString, Styled, TestSupportExt, div,
    prelude::*, px,
};
use obelus_protocol::SessionSummary;

use crate::daemon::Connection;
use crate::queue::{SessionGroup, SessionQueue};
use crate::ui::{notice, status};

const SIDEBAR_WIDTH: f32 = 280.;

pub fn sidebar(
    connection: &Connection,
    queue: &SessionQueue,
    cx: &App,
) -> impl IntoElement + use<> {
    let contents = match connection {
        Connection::Connecting => status::connecting(cx),
        Connection::Disconnected { reason } => status::disconnected(reason, cx),
        Connection::Connected => pending_sessions(queue, cx),
    };
    let theme = cx.theme();
    div()
        .id("sidebar")
        .w(px(SIDEBAR_WIDTH))
        .h_full()
        .flex()
        .flex_col()
        .overflow_y_scroll()
        .bg(theme.sidebar)
        .text_color(theme.sidebar_foreground)
        .border_r_1()
        .border_color(theme.sidebar_border)
        .child(contents)
}

fn pending_sessions(queue: &SessionQueue, cx: &App) -> AnyElement {
    if !queue.has_pending() {
        return notice::notice("empty-queue", "No sessions waiting", cx);
    }
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_2()
        .children(
            queue
                .pending_groups()
                .into_iter()
                .map(|group| session_group(&group, cx)),
        )
        .into_any_element()
}

fn session_group(group: &SessionGroup<'_>, cx: &App) -> impl IntoElement + use<> {
    let path = SharedString::from(group.group.display().to_string());
    div()
        .id(SharedString::from(format!("group:{path}")))
        .role(Role::List)
        .test_support()
        .aria_label(path.clone())
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .px_2()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(group_name(group.group)),
        )
        .children(
            group
                .newest_first
                .iter()
                .map(|session| session_row(session)),
        )
}

fn session_row(session: &SessionSummary) -> impl IntoElement + use<> {
    let title = SharedString::from(session.metadata.filing.title.as_str().to_owned());
    div()
        .id(SharedString::from(session.metadata.id.as_str().to_owned()))
        .role(Role::ListItem)
        .test_support()
        .aria_label(title.clone())
        .px_2()
        .py_1()
        .rounded_md()
        .text_sm()
        .child(title)
}

fn group_name(group: &Path) -> SharedString {
    group
        .file_name()
        .unwrap_or(group.as_os_str())
        .to_string_lossy()
        .into_owned()
        .into()
}
