use gpui_kit::App;
use gpui_kit::base::{TextSelectionEvent, TextSelectionHandle};

use super::{DiffLinePosition, DiffLineRange};

pub(crate) struct LineSelectionState {
    range: Option<DiffLineRange>,
    anchor: Option<DiffLinePosition>,
    cursor: Option<DiffLinePosition>,
    text_selection: TextSelectionHandle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineSelectionChange {
    Unchanged,
    Changed,
}

impl LineSelectionState {
    pub(crate) fn claiming(text_selection: TextSelectionHandle) -> Self {
        Self {
            range: None,
            anchor: None,
            cursor: None,
            text_selection,
        }
    }

    pub(crate) fn range(&self) -> Option<&DiffLineRange> {
        self.range.as_ref()
    }

    pub(crate) fn anchor(&self) -> Option<&DiffLinePosition> {
        self.anchor.as_ref()
    }

    pub(crate) fn cursor(&self) -> Option<&DiffLinePosition> {
        self.cursor.as_ref()
    }

    pub(crate) fn holds_the_claim(&self, cx: &App) -> bool {
        self.text_selection.has_local_selection(cx)
    }

    pub(crate) fn replace(
        &mut self,
        range: Option<DiffLineRange>,
        cx: &mut App,
    ) -> LineSelectionChange {
        if self.range == range {
            return LineSelectionChange::Unchanged;
        }
        self.anchor = range.as_ref().map(DiffLineRange::start_position);
        self.cursor = range.as_ref().map(DiffLineRange::end_position);
        self.text_selection.set_local_selection(range.is_some(), cx);
        self.range = range;
        LineSelectionChange::Changed
    }

    pub(crate) fn select(
        &mut self,
        anchor: DiffLinePosition,
        cursor: DiffLinePosition,
        cx: &mut App,
    ) -> (DiffLineRange, LineSelectionChange) {
        let range = DiffLineRange::between(&anchor, &cursor);
        let change = if self.range.as_ref() == Some(&range) {
            LineSelectionChange::Unchanged
        } else {
            LineSelectionChange::Changed
        };
        self.range = Some(range.clone());
        self.anchor = Some(anchor);
        self.cursor = Some(cursor);
        self.text_selection.set_local_selection(true, cx);
        (range, change)
    }

    pub(crate) fn follow_text_selection(
        &mut self,
        event: &TextSelectionEvent,
        cx: &App,
    ) -> LineSelectionChange {
        self.follow_text_selection_activity(TextSelectionActivity::of(event), cx)
    }

    pub(crate) fn follow_text_selection_activity(
        &mut self,
        activity: TextSelectionActivity,
        cx: &App,
    ) -> LineSelectionChange {
        if self.holds_the_claim(cx) {
            return LineSelectionChange::Unchanged;
        }
        let dropped = match activity {
            TextSelectionActivity::Selected => {
                self.anchor = None;
                self.cursor = None;
                self.range.take()
            }
            TextSelectionActivity::Cleared => self.range.take(),
            TextSelectionActivity::Other => None,
        };
        match dropped {
            Some(_) => LineSelectionChange::Changed,
            None => LineSelectionChange::Unchanged,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextSelectionActivity {
    Selected,
    Cleared,
    Other,
}

impl TextSelectionActivity {
    fn of(event: &TextSelectionEvent) -> Self {
        match event {
            TextSelectionEvent::SelectionChanged(Some(_)) => Self::Selected,
            TextSelectionEvent::Cleared => Self::Cleared,
            _ => Self::Other,
        }
    }
}
