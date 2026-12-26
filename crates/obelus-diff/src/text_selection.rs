use std::ops::Range;

use gpui_kit::base::{TextSelectionContentKey, TextSelectionEndpoint, TextSelectionHandle};
use gpui_kit::{App, HighlightStyle};

use super::{
    DiffSide,
    document::{LineId, SourceLine},
};

pub(super) fn word_range(text: &str, mut offset: usize) -> Option<Range<usize>> {
    offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let character = text[offset..].chars().next()?;
    let class = |character: char| {
        if character == '_'
            || character.is_ascii_alphanumeric()
            || matches!(character, '\u{00C0}'..='\u{024F}' | '\u{0400}'..='\u{04FF}' | '\u{1E00}'..='\u{1EFF}' | '\u{0300}'..='\u{036F}')
        {
            1
        } else if matches!(character, '\n' | '\r') {
            0
        } else if character.is_whitespace() {
            2
        } else {
            0
        }
    };
    let kind = class(character);
    let connects = |character: &char| kind != 0 && class(*character) == kind;
    let start = text[..offset]
        .chars()
        .rev()
        .take(128)
        .take_while(connects)
        .fold(offset, |offset, character| offset - character.len_utf8());
    let end = offset + character.len_utf8();
    let end = text[end..]
        .chars()
        .take(128)
        .take_while(connects)
        .fold(end, |offset, character| offset + character.len_utf8());
    Some(start..end)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ContentKey {
    pub(crate) file: usize,
    pub(crate) side: DiffSide,
    pub(crate) offset: usize,
}

impl ContentKey {
    const FILE_SHIFT: u32 = 41;
    const SIDE_BIT: u64 = 1 << 40;
    const OFFSET_MASK: u64 = Self::SIDE_BIT - 1;

    pub(crate) fn document_order(self) -> u64 {
        let side = match self.side {
            DiffSide::Original => 0,
            DiffSide::Modified => Self::SIDE_BIT,
        };
        ((self.file as u64) << Self::FILE_SHIFT) | side | (self.offset as u64 & Self::OFFSET_MASK)
    }
}

impl From<ContentKey> for TextSelectionContentKey {
    fn from(key: ContentKey) -> Self {
        Self::new(key.document_order())
    }
}

impl From<TextSelectionContentKey> for ContentKey {
    fn from(key: TextSelectionContentKey) -> Self {
        let value = key.value();
        Self {
            file: (value >> Self::FILE_SHIFT) as usize,
            side: if value & Self::SIDE_BIT == 0 {
                DiffSide::Original
            } else {
                DiffSide::Modified
            },
            offset: (value & Self::OFFSET_MASK) as usize,
        }
    }
}

pub(crate) struct OwnedEnds {
    anchor: Option<TextSelectionEndpoint>,
    cursor: Option<TextSelectionEndpoint>,
}

impl OwnedEnds {
    pub(crate) fn of(text_selection: &TextSelectionHandle, cx: &App) -> Self {
        let Some(snapshot) = text_selection.snapshot(cx) else {
            return Self {
                anchor: None,
                cursor: None,
            };
        };
        let entity = Some(text_selection.entity_id());
        let owned = |end: TextSelectionEndpoint| (end.entity_id() == entity).then_some(end);
        Self {
            anchor: owned(snapshot.anchor()),
            cursor: owned(snapshot.cursor()),
        }
    }

    pub(crate) fn owns_anchor(&self) -> bool {
        self.anchor.is_some()
    }

    pub(crate) fn anchor(&self) -> Option<ContentKey> {
        Some(self.anchor?.content_key()?.into())
    }

    pub(crate) fn cursor(&self) -> Option<ContentKey> {
        Some(self.cursor?.content_key()?.into())
    }
}

pub(crate) struct SourceSelection {
    pub(crate) file: usize,
    pub(crate) side: DiffSide,
    pub(crate) range: Range<usize>,
}

impl SourceSelection {
    pub(crate) fn of(text_selection: &TextSelectionHandle, cx: &App) -> Option<Self> {
        let ends = OwnedEnds::of(text_selection, cx);
        let (anchor, cursor) = (ends.anchor()?, ends.cursor()?);
        (anchor.file == cursor.file && anchor.side == cursor.side && anchor.offset != cursor.offset)
            .then(|| Self {
                file: anchor.file,
                side: anchor.side,
                range: anchor.offset.min(cursor.offset)..anchor.offset.max(cursor.offset),
            })
    }

    pub(crate) fn highlight_in(
        &self,
        line: LineId,
        source: &SourceLine,
        cx: &App,
    ) -> Option<(Range<usize>, HighlightStyle)> {
        if self.file != line.file || self.side != line.side {
            return None;
        }
        let line_start = source.source().start;
        let start = self.range.start.max(line_start);
        let end = self.range.end.min(source.content_end());
        (start < end).then(|| {
            (
                source.display_range(start - line_start..end - line_start),
                HighlightStyle {
                    background_color: Some(gpui_kit::component::ActiveTheme::theme(cx).selection),
                    ..Default::default()
                },
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(file: usize, side: DiffSide, offset: usize) -> ContentKey {
        ContentKey { file, side, offset }
    }

    #[test]
    fn a_content_key_survives_the_trip_through_text_selection() {
        for original in [
            key(0, DiffSide::Original, 0),
            key(3, DiffSide::Modified, 17),
            key(12, DiffSide::Original, (1 << 40) - 1),
        ] {
            let carried = TextSelectionContentKey::from(original);
            assert_eq!(ContentKey::from(carried), original);
        }
    }

    #[test]
    fn document_order_runs_by_file_then_original_before_modified_then_offset() {
        let ordered = [
            key(0, DiffSide::Original, 900),
            key(0, DiffSide::Modified, 0),
            key(0, DiffSide::Modified, 5),
            key(1, DiffSide::Original, 0),
        ];
        assert!(
            ordered
                .windows(2)
                .all(|pair| pair[0].document_order() < pair[1].document_order())
        );
    }
}
