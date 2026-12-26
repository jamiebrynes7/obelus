use gpui_kit::component::input::TextareaState;
use gpui_kit::{App, AppContext, Context, Entity, SharedString, Window};
use obelus_protocol::{Ruling, Verdict};

use crate::ui::QueueWindow;
use crate::ui::annotation::{AnnotationDraft, DraftAnchor};
use crate::ui::annotation_card::CardAccess;
use crate::ui::annotation_id::AnnotationId;
use crate::ui::reviewed_files::ReviewedFiles;

const COMMENT_ROWS: usize = 3;
const ANNOTATION_ROWS: usize = 3;

pub struct DecisionDraft {
    overall_comment: Entity<TextareaState>,
    annotations: Vec<AnnotationDraft>,
    annotation_ids_issued: usize,
    overall_comment_revealed: bool,
    staged_verdict: Verdict,
    submission: Submission,
    reviewed_files: ReviewedFiles,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Submission {
    Editing,
    Sending,
    Recorded,
    NotRecorded { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unsendable {
    AlreadySent,
    UnsavedAnnotation(AnnotationId),
}

impl Submission {
    fn can_send(&self) -> bool {
        matches!(self, Self::Editing | Self::NotRecorded { .. })
    }
}

impl DecisionDraft {
    pub fn new(window: &mut Window, cx: &mut Context<QueueWindow>) -> Self {
        let overall_comment = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Overall comment (optional)")
                .rows(COMMENT_ROWS)
        });
        Self {
            overall_comment,
            annotations: Vec::new(),
            annotation_ids_issued: 0,
            overall_comment_revealed: false,
            staged_verdict: Verdict::Approved,
            submission: Submission::Editing,
            reviewed_files: ReviewedFiles::default(),
        }
    }

    pub fn is_editable(&self) -> bool {
        self.submission.can_send()
    }

    pub fn card_access(&self) -> CardAccess {
        if self.is_editable() {
            CardAccess::Editable
        } else {
            CardAccess::ReadOnly
        }
    }

    pub fn submission(&self) -> &Submission {
        &self.submission
    }

    pub fn overall_comment(&self) -> &Entity<TextareaState> {
        &self.overall_comment
    }

    pub fn has_overall_comment(&self, cx: &App) -> bool {
        !self.overall_comment.read(cx).value().trim().is_empty()
    }

    pub fn is_overall_comment_revealed(&self) -> bool {
        self.overall_comment_revealed
    }

    pub fn toggle_overall_comment(&mut self) {
        self.overall_comment_revealed = !self.overall_comment_revealed;
    }

    pub fn staged_verdict(&self) -> Verdict {
        self.staged_verdict
    }

    pub fn stage_verdict(&mut self, verdict: Verdict) {
        if self.is_editable() {
            self.staged_verdict = verdict;
        }
    }

    pub fn reviewed_files(&self) -> &ReviewedFiles {
        &self.reviewed_files
    }

    #[must_use = "a draft frozen for sending refuses the mark, so its diff must not collapse"]
    pub fn mark_file_reviewed(&mut self, path: SharedString, reviewed: bool) -> bool {
        if !self.is_editable() {
            return false;
        }
        self.reviewed_files.mark(path, reviewed);
        true
    }

    pub fn annotations(&self) -> &[AnnotationDraft] {
        &self.annotations
    }

    pub fn annotate(
        &mut self,
        anchor: DraftAnchor,
        window: &mut Window,
        cx: &mut Context<QueueWindow>,
    ) -> Option<&AnnotationDraft> {
        if !self.is_editable() {
            return None;
        }
        let blank_draft_moves = self
            .annotations
            .last()
            .is_some_and(|draft| draft.is_fresh_and_blank(cx));
        if blank_draft_moves {
            let draft = self.annotations.last_mut()?;
            draft.move_to(anchor);
            return Some(draft);
        }
        let comment = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Comment")
                .rows(ANNOTATION_ROWS)
        });
        let id = AnnotationId::Drafted(self.annotation_ids_issued);
        self.annotation_ids_issued += 1;
        self.annotations
            .push(AnnotationDraft::new(id, anchor, comment));
        self.annotations.last()
    }

    pub fn remove_annotation(&mut self, id: &AnnotationId) {
        if self.is_editable() {
            self.annotations.retain(|annotation| annotation.id != *id);
        }
    }

    pub fn annotation_mut(&mut self, id: &AnnotationId) -> Option<&mut AnnotationDraft> {
        if !self.is_editable() {
            return None;
        }
        self.annotations
            .iter_mut()
            .find(|annotation| annotation.id == *id)
    }

    pub fn begin_sending(&mut self, cx: &Context<QueueWindow>) -> Result<Ruling, Unsendable> {
        if !self.submission.can_send() {
            return Err(Unsendable::AlreadySent);
        }
        if let Some(unsaved) = self
            .annotations
            .iter()
            .find(|annotation| annotation.holds_unsaved_work(cx))
        {
            return Err(Unsendable::UnsavedAnnotation(unsaved.id));
        }
        self.submission = Submission::Sending;
        let typed = self.overall_comment.read(cx).value();
        let comment = (!typed.trim().is_empty()).then(|| typed.to_string());
        let annotations = self
            .annotations
            .iter()
            .filter_map(|annotation| annotation.annotation(cx))
            .collect();
        Ok(Ruling {
            verdict: self.staged_verdict,
            comment,
            annotations,
        })
    }

    pub fn sent(&mut self, outcome: anyhow::Result<()>) {
        self.submission = match outcome {
            Ok(()) => Submission::Recorded,
            Err(error) => Submission::NotRecorded {
                reason: error.to_string(),
            },
        };
    }
}
