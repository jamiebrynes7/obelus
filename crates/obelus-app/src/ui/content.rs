use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, Context, IntoElement, ParentElement, Role, SharedString, Styled,
    TestSupportExt, div, prelude::*,
};
use obelus_protocol::Decision;

use crate::content::{LoadFailure, OpenSession};
use crate::daemon::Connection;
use crate::ui::QueueWindow;
use crate::ui::decision_draft::DecisionDraft;
use crate::ui::file_tree::{FileTreeColumn, file_tree};
use crate::ui::shown_content::ShownContent;
use crate::ui::{diff, markdown, notice};

pub enum OpenDecision<'a> {
    Drafting(&'a DecisionDraft),
    Decided(&'a Decision),
}

pub fn content_pane(
    open_session: &OpenSession<ShownContent>,
    connection: &Connection,
    decision: Option<&OpenDecision>,
    file_tree_column: FileTreeColumn,
    cx: &Context<QueueWindow>,
) -> impl IntoElement + use<> {
    let pane = div()
        .id("content")
        .test_support()
        .flex_1()
        .min_h_0()
        .w_full();
    match open_session {
        OpenSession::Nothing => pane.overflow_y_scroll().child(notice::notice(
            "no-open-session",
            "Select a session to read it",
            cx,
        )),
        OpenSession::Loading { .. } => {
            pane.overflow_y_scroll()
                .child(notice::notice("loading-session", "Loading…", cx))
        }
        OpenSession::Unavailable {
            failure: LoadFailure::DaemonGone { .. },
            ..
        } if *connection != Connection::Connected => {
            pane.overflow_y_scroll().child(notice::notice(
                "session-waiting-for-obelusd",
                "This session loads once obelusd is back",
                cx,
            ))
        }
        OpenSession::Unavailable {
            failure:
                LoadFailure::DaemonGone { reason }
                | LoadFailure::Rejected { reason, .. }
                | LoadFailure::Failed { reason },
            ..
        } => pane.overflow_y_scroll().child(unavailable(reason, cx)),
        OpenSession::Showing {
            content: ShownContent::Markdown(doc),
            ..
        } => {
            let recorded = match decision {
                Some(OpenDecision::Decided(decision)) => decision.ruling.annotations.as_slice(),
                Some(OpenDecision::Drafting(_)) | None => &[],
            };
            pane.overflow_y_scroll()
                .child(markdown::markdown_doc(doc, recorded, cx))
        }
        OpenSession::Showing {
            content: ShownContent::Diff(review),
            ..
        } => pane.child(
            div()
                .size_full()
                .flex()
                .child(file_tree(review, file_tree_column, cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .child(diff::diff(review, decision, cx)),
                ),
        ),
        OpenSession::Showing {
            content: ShownContent::EmptyPatch,
            ..
        } => pane.overflow_y_scroll().child(notice::notice(
            "empty-patch",
            "This patch changes no files",
            cx,
        )),
        OpenSession::Showing {
            content: ShownContent::UnparsedPatch { source, error },
            ..
        } => pane
            .overflow_y_scroll()
            .child(diff::unparsed_patch(source, error, cx)),
    }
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
