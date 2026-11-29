use std::path::Path;

use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, Context, Entity, IntoElement, ParentElement, Render, Role, SharedString,
    Styled, Subscription, TestSupportExt, Window, div, prelude::*, px,
};
use obelus_protocol::SessionSummary;

use crate::daemon_link::{DaemonLink, LinkState};
use crate::pending_sessions::{PendingSessions, SessionGroup};

const SIDEBAR_WIDTH: f32 = 280.;

pub struct QueueWindow {
    link: Entity<DaemonLink>,
    _rerender_on_link_change: Subscription,
}

impl QueueWindow {
    pub fn new(link: Entity<DaemonLink>, cx: &mut Context<Self>) -> Self {
        let rerender_on_link_change = cx.observe(&link, |_, _, cx| cx.notify());
        Self {
            link,
            _rerender_on_link_change: rerender_on_link_change,
        }
    }
}

impl Render for QueueWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar_contents = match self.link.read(cx).state() {
            LinkState::Connecting => notice("connecting", "Connecting to obelusd…", cx),
            LinkState::Disconnected { reason } => disconnected(reason, cx),
            LinkState::Connected(pending) => pending_sidebar(pending, cx),
        };
        let theme = cx.theme();
        div()
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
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
                    .child(sidebar_contents),
            )
            .child(div().flex_1())
    }
}

fn pending_sidebar(pending: &PendingSessions, cx: &App) -> AnyElement {
    if pending.is_empty() {
        return notice("empty-queue", "No sessions waiting", cx);
    }
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_2()
        .children(
            pending
                .groups()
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

fn disconnected(reason: &str, cx: &App) -> AnyElement {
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

fn notice(id: &'static str, text: &'static str, cx: &App) -> AnyElement {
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
