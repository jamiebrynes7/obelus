use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, Context, IntoElement, ParentElement, Role, SharedString, Styled,
    TestSupportExt, div, prelude::*,
};
use obelus_protocol::{Anchor, Decision};

use crate::content::{AnnotatedDoc, LoadFailure, OpenSession};
use crate::daemon::Connection;
use crate::queue::SessionQueue;
use crate::ui::QueueWindow;
use crate::ui::comments_column::CommentsColumn;
use crate::ui::decision_draft::DecisionDraft;
use crate::ui::diff::ReviewDiff;
use crate::ui::file_tree::file_tree;
use crate::ui::image_regions::RecordedRegion;
use crate::ui::lightbox::lightbox;
use crate::ui::navigator::NavigatorColumn;
use crate::ui::nothing_to_review::nothing_to_review;
use crate::ui::review_description::review_description;
use crate::ui::reviewed_files::ReviewedFiles;
use crate::ui::shown_content::{ShownContent, ShownPatch};
use crate::ui::sidebar::SidebarView;
use crate::ui::{diff, markdown, notice, status};

pub enum OpenDecision<'a> {
    Drafting(&'a DecisionDraft),
    Decided(&'a Decision),
}

impl<'a> OpenDecision<'a> {
    pub fn reviewed_files(&self) -> Option<&'a ReviewedFiles> {
        match self {
            Self::Drafting(draft) => Some(draft.reviewed_files()),
            Self::Decided(_) => None,
        }
    }

    pub fn recorded_regions(&self, annotated: &AnnotatedDoc) -> Vec<RecordedRegion<'a>> {
        match self {
            Self::Decided(decision) => {
                RecordedRegion::all_in(annotated, &decision.ruling.annotations)
            }
            Self::Drafting(_) => Vec::new(),
        }
    }

    pub fn has_doc_annotations(&self) -> bool {
        match self {
            Self::Drafting(draft) => draft
                .annotations()
                .iter()
                .any(|annotation| annotation.anchor.on_doc().is_some()),
            Self::Decided(decision) => decision
                .ruling
                .annotations
                .iter()
                .any(|annotation| matches!(annotation.anchor, Anchor::File(_))),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ContentColumns {
    pub navigator: NavigatorColumn,
    pub comments: CommentsColumn,
}

pub struct ContentSessions<'a> {
    pub open: &'a OpenSession<ShownContent>,
    pub queue: &'a SessionQueue,
    pub listed: SidebarView,
}

fn nothing_open(
    connection: &Connection,
    listed: SidebarView,
    queue: &SessionQueue,
    cx: &App,
) -> AnyElement {
    match connection {
        Connection::Connecting => status::main_pane_connecting(),
        Connection::Disconnected { reason } => status::main_pane_disconnected(reason, cx),
        Connection::Connected if listed == SidebarView::Pending && !queue.has_pending() => {
            nothing_to_review(cx)
        }
        Connection::Connected => {
            notice::centred_notice("no-open-session", "Select a session to read it", cx)
        }
    }
}

pub fn content_pane(
    sessions: ContentSessions<'_>,
    connection: &Connection,
    decision: Option<&OpenDecision>,
    columns: ContentColumns,
    find_bar: Option<AnyElement>,
    scale_factor: f32,
    cx: &Context<QueueWindow>,
) -> impl IntoElement + use<> {
    let column = div().flex_1().min_h_0().w_full().flex().flex_col();
    let pane = div()
        .id("content")
        .test_support()
        .flex_1()
        .min_h_0()
        .w_full();
    let ContentSessions {
        open,
        queue,
        listed,
    } = sessions;
    match open {
        OpenSession::Nothing => column
            .children(find_bar)
            .child(pane.child(nothing_open(connection, listed, queue, cx))),
        OpenSession::Loading { .. } => {
            column
                .children(find_bar)
                .child(pane.overflow_y_scroll().child(notice::notice(
                    "loading-session",
                    "Loading…",
                    cx,
                )))
        }
        OpenSession::Unavailable {
            failure: LoadFailure::DaemonGone { .. },
            ..
        } if *connection != Connection::Connected => {
            column
                .children(find_bar)
                .child(pane.overflow_y_scroll().child(notice::notice(
                    "session-waiting-for-obelusd",
                    "This session loads once obelusd is back",
                    cx,
                )))
        }
        OpenSession::Unavailable {
            failure:
                LoadFailure::DaemonGone { reason }
                | LoadFailure::Rejected { reason, .. }
                | LoadFailure::Failed { reason },
            ..
        } => column
            .children(find_bar)
            .child(pane.overflow_y_scroll().child(unavailable(reason, cx))),
        OpenSession::Showing {
            content: ShownContent::Annotate(doc),
            ..
        } => column.children(find_bar).child(
            pane.relative()
                .child(markdown::annotate_view(
                    doc,
                    decision,
                    columns,
                    scale_factor,
                    cx,
                ))
                .children(
                    doc.lightboxed()
                        .map(|lightboxed| lightbox(lightboxed, decision, doc.annotated(), cx)),
                ),
        ),
        OpenSession::Showing {
            content: ShownContent::Review { description, patch },
            ..
        } => column.child(
            pane.flex()
                .flex_col()
                .children(
                    description
                        .as_ref()
                        .map(|description| review_description(description, cx)),
                )
                .children(find_bar)
                .child(div().flex_1().min_h_0().w_full().child(shown_patch(
                    patch,
                    decision,
                    columns.navigator,
                    cx,
                ))),
        ),
    }
}

fn shown_patch(
    patch: &ShownPatch<ReviewDiff>,
    decision: Option<&OpenDecision>,
    navigator_column: NavigatorColumn,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    match patch {
        ShownPatch::Diff(review) => {
            let tree = match review.panes().filter(|_| !navigator_column.hidden) {
                Some(panes) => panes.file_tree(navigator_column),
                None => file_tree(
                    review,
                    decision.and_then(OpenDecision::reviewed_files),
                    navigator_column,
                    cx,
                ),
            };
            let body = match review.panes() {
                Some(panes) => panes.diff(),
                None => diff::diff(review, decision, cx),
            };
            div()
                .size_full()
                .flex()
                .child(tree)
                .child(div().flex_1().min_w_0().h_full().child(body))
                .into_any_element()
        }
        ShownPatch::Empty => scrolling_patch(notice::notice(
            "empty-patch",
            "This patch changes no files",
            cx,
        )),
        ShownPatch::Unparsed { source, error } => {
            scrolling_patch(diff::unparsed_patch(source, error, cx))
        }
    }
}

fn scrolling_patch(shown: impl IntoElement) -> AnyElement {
    div()
        .id("shown-patch")
        .size_full()
        .overflow_y_scroll()
        .child(shown)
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
