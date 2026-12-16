use std::collections::HashMap;
use std::ops::Range;

use gpui_kit::{ElementId, Hsla, SharedString};

use super::DiffLinePosition;

#[derive(Clone)]
pub struct DiffSpanHighlight {
    position: DiffLinePosition,
    span: Range<usize>,
    background: Option<Hsla>,
}

impl DiffSpanHighlight {
    pub fn new(position: DiffLinePosition, span: Range<usize>) -> Self {
        Self {
            position,
            span,
            background: None,
        }
    }
    pub fn with_background(mut self, background: impl Into<Hsla>) -> Self {
        self.background = Some(background.into());
        self
    }
    pub fn position(&self) -> &DiffLinePosition {
        &self.position
    }
    pub fn span(&self) -> Range<usize> {
        self.span.clone()
    }
    pub fn background(&self) -> Option<Hsla> {
        self.background
    }
}

#[derive(Clone)]
pub struct DiffGutterMarker {
    id: ElementId,
    position: DiffLinePosition,
    label: SharedString,
}

impl DiffGutterMarker {
    pub fn new(id: impl Into<ElementId>, position: DiffLinePosition) -> Self {
        Self {
            id: id.into(),
            position,
            label: SharedString::default(),
        }
    }
    pub fn with_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn id(&self) -> &ElementId {
        &self.id
    }
    pub fn position(&self) -> &DiffLinePosition {
        &self.position
    }
    pub fn label(&self) -> &SharedString {
        &self.label
    }
}

#[derive(Default)]
pub(super) struct SpanHighlights {
    lines: HashMap<DiffLinePosition, Vec<DiffSpanHighlight>>,
}

impl SpanHighlights {
    pub(super) fn new(highlights: impl IntoIterator<Item = DiffSpanHighlight>) -> Self {
        let mut index = Self::default();
        for highlight in highlights {
            index
                .lines
                .entry(highlight.position.clone())
                .or_default()
                .push(highlight);
        }
        index
    }

    pub(super) fn at(&self, position: &DiffLinePosition) -> Option<&[DiffSpanHighlight]> {
        self.lines.get(position).map(Vec::as_slice)
    }
}

#[derive(Default)]
pub(super) struct GutterMarkers {
    lines: HashMap<DiffLinePosition, DiffGutterMarker>,
}

impl GutterMarkers {
    pub(super) fn new(markers: impl IntoIterator<Item = DiffGutterMarker>) -> Self {
        let mut index = Self::default();
        for marker in markers {
            index.lines.entry(marker.position.clone()).or_insert(marker);
        }
        index
    }

    pub(super) fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub(super) fn at(&self, position: &DiffLinePosition) -> Option<&DiffGutterMarker> {
        self.lines.get(position)
    }
}
