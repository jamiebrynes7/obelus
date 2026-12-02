use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme, Disableable};
use gpui_kit::{
    AnyElement, AppContext, Context, ElementId, Entity, IntoElement, ParentElement, Role,
    SharedString, Styled, TestSupportExt, Window, div, prelude::*,
};
use obelus_protocol::{Decision, Ruling, Verdict};

use crate::ui::QueueWindow;
use crate::ui::annotation_draft::{AnnotationDraft, LineAnchor};

const COMMENT_ROWS: usize = 3;
const ANNOTATION_ROWS: usize = 2;

pub struct DecisionDraft {
    comment: Entity<TextareaState>,
    annotations: Vec<AnnotationDraft>,
    annotation_ids_issued: usize,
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
            annotations: Vec::new(),
            annotation_ids_issued: 0,
            submission: Submission::Editing,
        }
    }

    pub fn is_editable(&self) -> bool {
        self.submission.can_send()
    }

    pub fn annotations(&self) -> &[AnnotationDraft] {
        &self.annotations
    }

    pub fn annotate(
        &mut self,
        anchor: LineAnchor,
        window: &mut Window,
        cx: &mut Context<QueueWindow>,
    ) -> Option<&AnnotationDraft> {
        if !self.is_editable() {
            return None;
        }
        let blank_draft_moves = self
            .annotations
            .last()
            .is_some_and(|draft| draft.is_blank(cx));
        if blank_draft_moves {
            let draft = self.annotations.last_mut()?;
            draft.anchor = anchor;
            return Some(draft);
        }
        let comment = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Comment")
                .rows(ANNOTATION_ROWS)
        });
        let id = ElementId::from(("annotation", self.annotation_ids_issued));
        self.annotation_ids_issued += 1;
        self.annotations.push(AnnotationDraft {
            id,
            anchor,
            comment,
        });
        self.annotations.last()
    }

    pub fn remove_annotation(&mut self, id: &ElementId) {
        if self.is_editable() {
            self.annotations.retain(|annotation| annotation.id != *id);
        }
    }

    pub fn begin_sending(&mut self, verdict: Verdict, cx: &Context<QueueWindow>) -> Option<Ruling> {
        if !self.submission.can_send() {
            return None;
        }
        self.submission = Submission::Sending;
        let typed = self.comment.read(cx).value();
        let comment = (!typed.trim().is_empty()).then(|| typed.to_string());
        let annotations = self
            .annotations
            .iter()
            .filter_map(|annotation| annotation.annotation(cx))
            .collect();
        Some(Ruling {
            verdict,
            comment,
            annotations,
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
    let locked = !draft.is_editable();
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
