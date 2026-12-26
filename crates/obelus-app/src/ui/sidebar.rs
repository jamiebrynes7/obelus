use std::path::Path;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{ContextMenuExt, PopupMenuItem};
use gpui_kit::component::resizable::{HandleEdge, resize_handle};
use gpui_kit::component::{ActiveTheme, Icon, Sizable};
use gpui_kit::{
    AnyElement, Axis, ClickEvent, Context, Div, DragMoveEvent, ElementId, Empty, FontWeight,
    IntoElement, ParentElement, Pixels, Render, Role, SharedString, Styled, TestSupportExt, Window,
    div, prelude::*, px,
};
use jiff::Timestamp;
use obelus_protocol::{SessionId, SessionSummary, display_path, group_name};

use crate::daemon::Connection;
use crate::queue::read_state::ReadState;
use crate::queue::{DecidedSession, SessionGroup, SessionQueue};
use crate::ui::read_state::{MARKER_GAP, MARKER_INDENT, ReadStatePresentation};
use crate::ui::session_labels::{age, kind_and_size};
use crate::ui::title_bar::{SIDEBAR_TITLE_BAR_ID, TrafficLights, title_bar_row};
use crate::ui::verdict::VerdictPresentation;
use crate::ui::{QueueWindow, notice, status};

pub(crate) const SIDEBAR_ID: &str = "sidebar";
pub(crate) const GROUP_ID_PREFIX: &str = "group:";

pub fn session_row_id(id: &SessionId) -> ElementId {
    ElementId::Name(id.as_str().to_owned().into())
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidebarWidth(Pixels);

impl SidebarWidth {
    pub const NARROWEST: Self = Self(px(200.));
    pub const WIDEST: Self = Self(px(560.));

    pub fn clamped(width: Pixels) -> Self {
        Self(width.clamp(Self::NARROWEST.0, Self::WIDEST.0))
    }

    pub fn pixels(self) -> Pixels {
        self.0
    }
}

impl Default for SidebarWidth {
    fn default() -> Self {
        Self(px(280.))
    }
}

#[derive(Clone)]
struct SidebarEdgeDrag;

impl Render for SidebarEdgeDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SidebarView {
    #[default]
    Pending,
    Done,
}

#[derive(Clone, Copy)]
pub struct SidebarSessions<'a> {
    pub queue: &'a SessionQueue,
    pub open_id: Option<&'a SessionId>,
}

pub fn sidebar(
    connection: &Connection,
    sessions: SidebarSessions<'_>,
    user_home: Option<&Path>,
    view: SidebarView,
    width: SidebarWidth,
    traffic_lights: TrafficLights,
    cx: &Context<QueueWindow>,
) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let frame = div()
        .id(SIDEBAR_ID)
        .relative()
        .w(width.pixels())
        .min_w(SidebarWidth::NARROWEST.pixels())
        .h_full()
        .flex()
        .flex_col()
        .bg(theme.sidebar)
        .text_color(theme.sidebar_foreground)
        .child(title_bar_row(SIDEBAR_TITLE_BAR_ID, traffic_lights, cx))
        .on_drag_move(
            cx.listener(|this, event: &DragMoveEvent<SidebarEdgeDrag>, _, cx| {
                let width = event.event.position.x - event.bounds.left();
                this.resize_sidebar(SidebarWidth::clamped(width), cx);
            }),
        );
    let framed = match (connection, view) {
        (Connection::Connecting | Connection::Disconnected { .. }, _)
            if sessions.open_id.is_none() =>
        {
            frame
        }
        (Connection::Connecting, _) => {
            frame.child(scrolling("status-scroll", status::sidebar_connecting(cx)))
        }
        (Connection::Disconnected { reason }, _) => frame.child(scrolling(
            "status-scroll",
            status::sidebar_disconnected(reason, cx),
        )),
        (Connection::Connected, SidebarView::Pending) => frame
            .child(pending_header(sessions.queue, cx))
            .child(scrolling(
                "pending-scroll",
                pending_sessions(sessions, user_home, cx),
            ))
            .children(show_done(sessions.queue, cx)),
        (Connection::Connected, SidebarView::Done) => frame
            .child(done_header(cx))
            .child(scrolling("done-scroll", done_sessions(sessions, cx))),
    };
    framed.child(
        resize_handle("sidebar-edge", Axis::Horizontal)
            .inside(HandleEdge::Trailing)
            .on_drag(SidebarEdgeDrag, |drag, _, _, cx| cx.new(|_| drag.clone())),
    )
}

pub fn sidebar_toggle(hidden: bool, cx: &Context<QueueWindow>) -> Button {
    let (icon, action) = if hidden {
        (IconName::PanelLeftOpen, "Show sidebar")
    } else {
        (IconName::PanelLeftClose, "Hide sidebar")
    };
    Button::new("sidebar-toggle")
        .small()
        .ghost()
        .icon(Icon::new(icon))
        .tooltip(action)
        .accessibility_label(action)
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_sidebar(cx)))
}

fn scrolling(id: &'static str, contents: AnyElement) -> impl IntoElement {
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(contents)
}

fn pending_sessions(
    sessions: SidebarSessions<'_>,
    user_home: Option<&Path>,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let SidebarSessions { queue, open_id } = sessions;
    let now = Timestamp::now();
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_2()
        .children(
            queue
                .pending_groups()
                .into_iter()
                .map(|group| session_group(&group, open_id, user_home, now, cx)),
        )
        .into_any_element()
}

fn session_group(
    group: &SessionGroup<'_>,
    open_id: Option<&SessionId>,
    user_home: Option<&Path>,
    now: Timestamp,
    cx: &Context<QueueWindow>,
) -> impl IntoElement + use<> {
    div()
        .id(SharedString::from(format!(
            "{GROUP_ID_PREFIX}{}",
            group.group.display()
        )))
        .role(Role::List)
        .test_support()
        .aria_label(display_path(group.group, user_home))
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
                .filter_map(|session| Some((*session, ReadState::of(session)?)))
                .map(|(session, read)| pending_row(session, read, open_id, now, cx)),
        )
}

fn show_done(queue: &SessionQueue, cx: &Context<QueueWindow>) -> Option<AnyElement> {
    let decided = queue.decided_count();
    if decided == 0 {
        return None;
    }
    let theme = cx.theme();
    Some(
        div()
            .id("show-done")
            .role(Role::Button)
            .test_support()
            .aria_label("Done")
            .flex()
            .items_center()
            .justify_between()
            .p_2()
            .border_t_1()
            .border_color(theme.sidebar_border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .text_sm()
                    .cursor_pointer()
                    .hover(|row| row.bg(theme.list_hover))
                    .child("Done")
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(decided.to_string()))
                            .child("›"),
                    ),
            )
            .on_click(cx.listener(|this, _, _, cx| this.show_in_sidebar(SidebarView::Done, cx)))
            .into_any_element(),
    )
}

fn view_header(cx: &Context<QueueWindow>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h_10()
        .border_b_1()
        .border_color(cx.theme().sidebar_border)
        .text_xs()
        .text_color(cx.theme().muted_foreground)
}

fn view_title(title: &'static str) -> Div {
    div().font_weight(FontWeight::SEMIBOLD).child(title)
}

fn pending_header(queue: &SessionQueue, cx: &Context<QueueWindow>) -> impl IntoElement + use<> {
    let pending = queue.pending_count();
    view_header(cx)
        .id("pending-header")
        .test_support()
        .aria_label(SharedString::from(format!("{pending} pending")))
        .justify_between()
        .px_4()
        .child(view_title("PENDING"))
        .child(SharedString::from(pending.to_string()))
}

fn done_header(cx: &Context<QueueWindow>) -> impl IntoElement + use<> {
    let back = "Back to pending sessions";
    view_header(cx)
        .gap_2()
        .px_2()
        .child(
            Button::new("back-to-pending")
                .small()
                .ghost()
                .icon(Icon::new(IconName::ChevronLeft))
                .tooltip(back)
                .accessibility_label(back)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.show_in_sidebar(SidebarView::Pending, cx)
                })),
        )
        .child(view_title("DONE"))
}

fn done_sessions(sessions: SidebarSessions<'_>, cx: &Context<QueueWindow>) -> AnyElement {
    let SidebarSessions { queue, open_id } = sessions;
    let decided = queue.decided_newest_first();
    if decided.is_empty() {
        return notice::notice("nothing-done", "No decided sessions", cx);
    }
    div()
        .id("done")
        .role(Role::List)
        .test_support()
        .aria_label("Done")
        .flex()
        .flex_col()
        .gap_1()
        .p_2()
        .children(decided.iter().map(|decided| done_row(decided, open_id, cx)))
        .into_any_element()
}

fn pending_row(
    session: &SessionSummary,
    read: ReadState,
    open_id: Option<&SessionId>,
    now: Timestamp,
    cx: &Context<QueueWindow>,
) -> impl IntoElement + use<> {
    let muted = cx.theme().muted_foreground;
    let detail = div()
        .text_xs()
        .text_color(muted)
        .truncate()
        .child(kind_and_size(session).styled(cx.theme()));
    let age = div()
        .flex_none()
        .text_xs()
        .text_color(muted)
        .child(age(session.metadata.created_at, now));
    let id = session.metadata.id.clone();
    let queue_window = cx.weak_entity();
    session_row(
        session,
        RowParts {
            label: read.row_label(session.metadata.filing.title.as_str()),
            read: Some(read),
            beside_title: Some(age.into_any_element()),
            detail: detail.into_any_element(),
        },
        open_id,
        cx,
    )
    .context_menu(move |menu, _, _| {
        let queue_window = queue_window.clone();
        let id = id.clone();
        menu.item(
            PopupMenuItem::new(read.toggle_action()).on_click(move |_, _, cx| {
                let id = id.clone();
                if let Err(error) =
                    queue_window.update(cx, |this, cx| this.mark(id, read.toggled(), cx))
                {
                    tracing::warn!(%error, "could not mark a session: its window is gone");
                }
            }),
        )
    })
}

fn done_row(
    decided: &DecidedSession<'_>,
    open_id: Option<&SessionId>,
    cx: &Context<QueueWindow>,
) -> impl IntoElement + use<> {
    let verdict = decided.decision.ruling.verdict;
    let detail = div()
        .text_xs()
        .text_color(verdict.color(cx))
        .child(verdict.label());
    session_row(
        decided.session,
        RowParts {
            label: SharedString::from(decided.session.metadata.filing.title.as_str().to_owned()),
            read: None,
            beside_title: None,
            detail: detail.into_any_element(),
        },
        open_id,
        cx,
    )
}

struct RowParts {
    label: SharedString,
    read: Option<ReadState>,
    beside_title: Option<AnyElement>,
    detail: AnyElement,
}

fn session_row(
    session: &SessionSummary,
    parts: RowParts,
    open_id: Option<&SessionId>,
    cx: &Context<QueueWindow>,
) -> impl InteractiveElement + ParentElement + Styled + IntoElement + use<> {
    let RowParts {
        label,
        read,
        beside_title,
        detail,
    } = parts;
    let id = session.metadata.id.clone();
    let title = SharedString::from(session.metadata.filing.title.as_str().to_owned());
    let theme = cx.theme();
    div()
        .id(session_row_id(&id))
        .role(Role::ListItem)
        .test_support()
        .aria_label(label)
        .flex()
        .flex_col()
        .px_2()
        .py_1()
        .rounded_md()
        .text_sm()
        .cursor_pointer()
        .hover(|row| row.bg(theme.list_hover))
        .when(open_id == Some(&id), |row| {
            row.bg(theme.list_active)
                .text_color(theme.sidebar_accent_foreground)
        })
        .on_click(cx.listener(move |this, _, _, cx| this.open(id.clone(), cx)))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap(MARKER_GAP)
                        .children(read.map(|read| read.marker(cx)))
                        .child(div().flex_1().min_w_0().truncate().child(title)),
                )
                .children(beside_title),
        )
        .child(
            div()
                .when(read.is_some(), |line| line.pl(MARKER_INDENT))
                .child(detail),
        )
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::SidebarWidth;

    #[test]
    fn a_width_inside_the_bounds_is_kept() {
        assert_eq!(SidebarWidth::clamped(px(400.)).pixels(), px(400.));
    }

    #[test]
    fn a_width_outside_the_bounds_is_clamped_to_the_nearest_bound() {
        assert_eq!(SidebarWidth::clamped(px(40.)), SidebarWidth::NARROWEST);
        assert_eq!(SidebarWidth::clamped(px(900.)), SidebarWidth::WIDEST);
    }
}
