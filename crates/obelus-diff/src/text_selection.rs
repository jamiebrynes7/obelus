use std::ops::Range;

use gpui_kit::base::TextSelectionHandle;
use gpui_kit::{App, HighlightStyle};

use super::{DiffSide, document::SourceLine, state::decode_key};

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

pub(crate) fn text_selection_source_range(
    text_selection: &TextSelectionHandle,
    cx: &App,
) -> Option<(usize, DiffSide, Range<usize>)> {
    let snapshot = text_selection.snapshot(cx)?;
    let entity = Some(text_selection.entity_id());
    if snapshot.anchor().entity_id() != entity || snapshot.cursor().entity_id() != entity {
        return None;
    }
    let (file, side, anchor) = decode_key(snapshot.anchor().content_key()?.value());
    let (other_file, other_side, cursor) = decode_key(snapshot.cursor().content_key()?.value());
    (file == other_file && side == other_side && anchor != cursor).then_some((
        file,
        side,
        anchor.min(cursor)..anchor.max(cursor),
    ))
}

pub(crate) fn text_selection_in_line(
    text_selection: &TextSelectionHandle,
    file: usize,
    side: DiffSide,
    line: &SourceLine,
    cx: &App,
) -> Option<(Range<usize>, HighlightStyle)> {
    let (text_selection_file, text_selection_side, range) =
        text_selection_source_range(text_selection, cx)?;
    if text_selection_file != file || text_selection_side != side {
        return None;
    }
    let line_start = line.source().start;
    let start = range.start.max(line_start);
    let end = range.end.min(line.content_end());
    (start < end).then(|| {
        (
            line.display_range(start - line_start..end - line_start),
            HighlightStyle {
                background_color: Some(gpui_kit::component::ActiveTheme::theme(cx).selection),
                ..Default::default()
            },
        )
    })
}
