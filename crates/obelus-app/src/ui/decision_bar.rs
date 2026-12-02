use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme, Disableable};
use gpui_kit::{
    AnyElement, AppContext, Context, Entity, IntoElement, ParentElement, Role, SharedString,
    Styled, TestSupportExt, Window, div, prelude::*,
};
use obelus_protocol::{Decision, Ruling, Verdict};

use crate::ui::QueueWindow;

const COMMENT_ROWS: usize = 3;

pub struct DecisionDraft {
    comment: Entity<TextareaState>,
    submission: Submission,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Submission {
    Editing,
    Sending,
    Recorded,
    NotRecorded { reason: String },
}

impl Submission {
    fn can_send(&self) -> bool {
        matches!(self, Self::Editing | Self::NotRecorded { .. })
    }
}

impl DecisionDraft {
    pub fn new(window: &mut Window, cx: &mut Context<QueueWindow>) -> Self {
        let comment = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Overall comment (optional)")
                .rows(COMMENT_ROWS)
        });
        Self {
            comment,
            submission: Submission::Editing,
        }
    }

    pub fn begin_sending(&mut self, verdict: Verdict, cx: &Context<QueueWindow>) -> Option<Ruling> {
        if !self.submission.can_send() {
            return None;
        }
        self.submission = Submission::Sending;
        let typed = self.comment.read(cx).value();
        let comment = (!typed.trim().is_empty()).then(|| typed.to_string());
        Some(Ruling {
            verdict,
            comment,
            annotations: Vec::new(),
        })
    }

    pub fn sent(&mut self, outcome: anyhow::Result<Decision>) {
        self.submission = match outcome {
            Ok(_) => Submission::Recorded,
            Err(error) => Submission::NotRecorded {
                reason: error.to_string(),
            },
        };
    }
}

pub fn decision_bar(draft: &DecisionDraft, cx: &Context<QueueWindow>) -> AnyElement {
    let theme = cx.theme();
    let locked = !draft.submission.can_send();
    div()
        .id("decision-bar")
        .test_support()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .border_t_1()
        .border_color(theme.border)
        .bg(theme.background)
        .when_some(not_recorded(&draft.submission, cx), |bar, not_recorded| {
            bar.child(not_recorded)
        })
        .child(
            div().id("decision-comment").test_support().child(
                Textarea::new(&draft.comment)
                    .aria_label("Overall comment")
                    .disabled(locked),
            ),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap_2()
                .child(verdict_button(
                    "dismiss",
                    "Dismiss",
                    Verdict::Dismissed,
                    locked,
                    cx,
                ))
                .child(verdict_button(
                    "request-changes",
                    "Request changes",
                    Verdict::ChangesRequested,
                    locked,
                    cx,
                ))
                .child(
                    verdict_button("approve", "Approve", Verdict::Approved, locked, cx).primary(),
                ),
        )
        .into_any_element()
}

fn verdict_button(
    id: &'static str,
    label: &'static str,
    verdict: Verdict,
    locked: bool,
    cx: &Context<QueueWindow>,
) -> Button {
    Button::new(id)
        .label(label)
        .disabled(locked)
        .on_click(cx.listener(move |this, _, _, cx| this.decide(verdict, cx)))
}

fn not_recorded(submission: &Submission, cx: &Context<QueueWindow>) -> Option<AnyElement> {
    let Submission::NotRecorded { reason } = submission else {
        return None;
    };
    let reason = SharedString::from(reason.clone());
    Some(
        div()
            .id("decision-not-recorded")
            .role(Role::Alert)
            .test_support()
            .aria_label(reason.clone())
            .flex()
            .flex_col()
            .gap_1()
            .child(div().text_sm().child("The decision was not recorded."))
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(reason),
            )
            .into_any_element(),
    )
}
