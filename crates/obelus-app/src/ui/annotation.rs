use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use gpui_kit::component::input::TextareaState;
use gpui_kit::{App, Entity, SharedString};
use obelus_diff::{DiffFile, DiffLinePosition, DiffLineRange, DiffSide};
use obelus_protocol::{
    Anchor, Annotation, ColumnRange, DiffLines, FileLines, FileSpan, ImageRegion, LineRange,
    PixelRegion,
};

use crate::content::{
    Block, Cell, CellAt, DocImage, DocRef, MarkdownDoc, Referenced, RowPlace, Table,
};
use crate::ui::annotation_id::AnnotationId;
use crate::ui::line_ending::without_final_line_ending;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineAnchor {
    shown_as: SharedString,
    lines: DiffLines,
    last_line: DiffLinePosition,
    quote: String,
}

impl LineAnchor {
    pub fn of(
        range: &DiffLineRange,
        file: &DiffFile,
        has_line: impl Fn(&DiffLinePosition) -> bool,
    ) -> Option<Self> {
        let lines = if range.side() == range.end_side() {
            let span = range.start().min(range.end())..=range.start().max(range.end());
            let lines = side_lines(file, range.side(), span)?;
            match range.side() {
                DiffSide::Original => DiffLines::Old(lines),
                DiffSide::Modified => DiffLines::New(lines),
            }
        } else {
            let rows = rows_between(file, range)?;
            let lines_spanned_on = |side| side_lines(file, side, span_on(side, &rows)?);
            DiffLines::OldAndNew {
                old: lines_spanned_on(DiffSide::Original)?,
                new: lines_spanned_on(DiffSide::Modified)?,
            }
        };
        Self::on(file, lines, String::new(), has_line)
    }

    pub fn of_recorded(
        annotation: &Annotation,
        files: &[DiffFile],
        has_line: impl Fn(&DiffLinePosition) -> bool,
    ) -> Option<Self> {
        let Anchor::Diff(lines) = &annotation.anchor else {
            return None;
        };
        let file = files.iter().find(|file| names(file, lines))?;
        Self::on(file, lines.clone(), annotation.quote.clone(), has_line)
    }

    fn on(
        file: &DiffFile,
        lines: DiffLines,
        quote: String,
        has_line: impl Fn(&DiffLinePosition) -> bool,
    ) -> Option<Self> {
        let anchor = Self {
            shown_as: file.path().clone(),
            last_line: last_line_of(&lines, file)?,
            lines,
            quote,
        };
        let carried = anchor.every_line().all(|line| has_line(&line));
        carried.then_some(anchor)
    }

    pub fn quoting(self, quoted_lines: &str) -> Self {
        Self {
            quote: without_final_line_ending(quoted_lines).to_owned(),
            ..self
        }
    }

    pub fn last_line(&self) -> &DiffLinePosition {
        &self.last_line
    }

    pub fn every_line(&self) -> impl Iterator<Item = DiffLinePosition> + '_ {
        [DiffSide::Original, DiffSide::Modified]
            .into_iter()
            .filter_map(|side| Some((side, self.lines.on_side(side)?)))
            .flat_map(move |(side, lines)| {
                RangeInclusive::<usize>::from(lines.lines)
                    .map(move |line| DiffLinePosition::new(self.shown_as.clone(), side, line))
            })
    }

    pub fn location(&self) -> SharedString {
        diff_location(&self.lines)
    }

    fn annotated(&self, comment: String) -> Annotation {
        Annotation {
            anchor: Anchor::Diff(self.lines.clone()),
            quote: self.quote.clone(),
            comment,
        }
    }
}

fn rows_between(file: &DiffFile, range: &DiffLineRange) -> Option<Vec<DiffLinePosition>> {
    let rows: Vec<DiffLinePosition> = file.source_lines().map(|(row, _)| row).collect();
    let row_of = |side, line| {
        let position = DiffLinePosition::new(range.path().clone(), side, line);
        rows.iter().position(|row| *row == position)
    };
    let start = row_of(range.side(), range.start())?;
    let end = row_of(range.end_side(), range.end())?;
    Some(rows[start.min(end)..=start.max(end)].to_vec())
}

fn span_on(side: DiffSide, rows: &[DiffLinePosition]) -> Option<RangeInclusive<usize>> {
    let mut lines = rows
        .iter()
        .filter(|row| row.side() == side)
        .map(DiffLinePosition::line);
    let first = lines.next()?;
    Some(first..=lines.next_back().unwrap_or(first))
}

fn side_lines(file: &DiffFile, side: DiffSide, span: RangeInclusive<usize>) -> Option<FileLines> {
    let (first, last) = (
        u32::try_from(*span.start()).ok()?,
        u32::try_from(*span.end()).ok()?,
    );
    Some(FileLines {
        file: PathBuf::from(file.path_on(side).as_str()),
        lines: LineRange::try_from([first, last]).ok()?,
    })
}

fn last_line_of(lines: &DiffLines, file: &DiffFile) -> Option<DiffLinePosition> {
    let last_on = |side, lines: &FileLines| {
        DiffLinePosition::new(
            file.path().clone(),
            side,
            *RangeInclusive::<usize>::from(lines.lines).end(),
        )
    };
    match lines {
        DiffLines::Old(old) => Some(last_on(DiffSide::Original, old)),
        DiffLines::New(new) => Some(last_on(DiffSide::Modified, new)),
        DiffLines::OldAndNew { .. } => file
            .source_lines()
            .map(|(row, _)| row)
            .filter(|row| {
                lines.on_side(row.side()).is_some_and(|lines| {
                    RangeInclusive::<usize>::from(lines.lines).contains(&row.line())
                })
            })
            .last(),
    }
}

trait LinesOnSide {
    fn on_side(&self, side: DiffSide) -> Option<&FileLines>;
}

impl LinesOnSide for DiffLines {
    fn on_side(&self, side: DiffSide) -> Option<&FileLines> {
        match side {
            DiffSide::Original => self.old_lines(),
            DiffSide::Modified => self.new_lines(),
        }
    }
}

fn names(file: &DiffFile, lines: &DiffLines) -> bool {
    [DiffSide::Original, DiffSide::Modified]
        .into_iter()
        .all(|side| {
            lines
                .on_side(side)
                .is_none_or(|lines| Path::new(file.path_on(side).as_str()) == lines.file)
        })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocAnchor {
    doc_ref: DocRef,
    span: FileSpan,
    quote: String,
}

impl DocAnchor {
    pub fn of(doc_ref: DocRef, doc: &MarkdownDoc, file: &Path) -> Option<Self> {
        let anchored = doc.blocks().get(doc_ref.block)?;
        let lines = commentable_lines(anchored)?;
        let Referenced::Cell(cell) = doc.resolve(doc_ref)? else {
            return Some(Self {
                doc_ref,
                span: FileSpan::from(FileLines {
                    file: file.to_owned(),
                    lines,
                }),
                quote: anchored.source.to_string(),
            });
        };
        Some(Self {
            doc_ref,
            span: cell_span(cell, file)?,
            quote: cell.source.to_string(),
        })
    }

    pub fn on_image_region(
        block: usize,
        image: &DocImage,
        region: PixelRegion,
        doc: &MarkdownDoc,
        file: &Path,
    ) -> Option<Self> {
        let lines = commentable_lines(doc.blocks().get(block)?)?;
        Some(Self {
            doc_ref: DocRef::block(block),
            span: FileSpan::narrowed_to_image_region(
                FileLines {
                    file: file.to_owned(),
                    lines,
                },
                ImageRegion {
                    image: image.name.to_string(),
                    region,
                },
            ),
            quote: image.source.to_string(),
        })
    }

    pub fn of_recorded(annotation: &Annotation, doc: &MarkdownDoc, file: &Path) -> Option<Self> {
        let Anchor::File(recorded) = &annotation.anchor else {
            return None;
        };
        if recorded.lines().file != file {
            return None;
        }
        let doc_ref = match recorded.columns() {
            None => doc
                .blocks()
                .iter()
                .position(|block| commentable_lines(block) == Some(recorded.lines().lines))
                .map(DocRef::block)?,
            Some(_) => cell_spanning(recorded, doc, file)?,
        };
        Some(Self {
            doc_ref,
            span: recorded.clone(),
            quote: annotation.quote.clone(),
        })
    }

    pub fn block(&self) -> usize {
        self.doc_ref.block
    }

    pub fn doc_ref(&self) -> DocRef {
        self.doc_ref
    }

    pub fn image_region(&self) -> Option<&ImageRegion> {
        self.span.image_region()
    }

    pub fn location(&self, doc: &MarkdownDoc) -> Option<SharedString> {
        let cell = self.doc_ref.cell?;
        let table = doc.blocks().get(self.doc_ref.block)?.table.as_ref()?;
        Some(cell_location(table, cell))
    }

    fn annotated(&self, comment: String) -> Annotation {
        Annotation {
            anchor: Anchor::File(self.span.clone()),
            quote: self.quote.clone(),
            comment,
        }
    }
}

fn cell_spanning(recorded: &FileSpan, doc: &MarkdownDoc, file: &Path) -> Option<DocRef> {
    doc.blocks()
        .iter()
        .enumerate()
        .filter(|(_, block)| block.kind.takes_comments())
        .flat_map(|(index, block)| block.leaf_refs(index))
        .find_map(|(doc_ref, referenced)| match referenced {
            Referenced::Cell(cell) if cell_span(cell, file).as_ref() == Some(recorded) => {
                Some(doc_ref)
            }
            Referenced::Block(_) | Referenced::Cell(_) => None,
        })
}

fn cell_span(cell: &Cell, file: &Path) -> Option<FileSpan> {
    let columns = [
        u32::try_from(*cell.columns.start()).ok()?,
        u32::try_from(*cell.columns.end()).ok()?,
    ];
    let lines = FileLines {
        file: file.to_owned(),
        lines: LineRange::try_from([
            u32::try_from(*cell.lines.start()).ok()?,
            u32::try_from(*cell.lines.end()).ok()?,
        ])
        .ok()?,
    };
    FileSpan::narrowed_to_columns(lines, columns).ok()
}

fn cell_location(table: &Table, CellAt { row, position }: CellAt) -> SharedString {
    let column = table
        .column_name(position)
        .map_or_else(|| format!("column {}", position + 1), str::to_owned);
    let row = match (table.row_place(row), table.row_name(row)) {
        (RowPlace::Header, _) => "header".to_owned(),
        (RowPlace::Body { .. }, Some(name)) => name.to_owned(),
        (RowPlace::Body { number }, None) => format!("row {number}"),
    };
    format!("{column} · {row}").into()
}

fn commentable_lines(block: &Block) -> Option<LineRange> {
    if !block.kind.takes_comments() {
        return None;
    }
    let (first, last) = (
        u32::try_from(*block.lines.start()).ok()?,
        u32::try_from(*block.lines.end()).ok()?,
    );
    LineRange::try_from([first, last]).ok()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftAnchor {
    Diff(LineAnchor),
    Doc(DocAnchor),
}

impl DraftAnchor {
    pub fn on_diff(&self) -> Option<&LineAnchor> {
        match self {
            Self::Diff(lines) => Some(lines),
            Self::Doc(_) => None,
        }
    }

    pub fn on_doc(&self) -> Option<&DocAnchor> {
        match self {
            Self::Doc(anchor) => Some(anchor),
            Self::Diff(_) => None,
        }
    }

    fn annotated(&self, comment: String) -> Annotation {
        match self {
            Self::Diff(lines) => lines.annotated(comment),
            Self::Doc(anchor) => anchor.annotated(comment),
        }
    }
}

pub fn recorded_location(annotation: &Annotation) -> SharedString {
    match &annotation.anchor {
        Anchor::File(span) => {
            let lines = format!(
                "{} · {}",
                span.lines().file.display(),
                span.lines().lines.label()
            );
            match (span.columns(), span.image_region()) {
                (Some(columns), _) => format!("{lines}, {}", columns.label()),
                (None, Some(region)) => format!("{lines}, {}", image_region(region)),
                (None, None) => lines,
            }
            .into()
        }
        Anchor::Diff(lines) => diff_location(lines),
    }
}

fn diff_location(lines: &DiffLines) -> SharedString {
    let on_side = |side: &str, lines: &FileLines| format!("{side} {}", lines.lines.label());
    match lines {
        DiffLines::Old(old) => format!("{} · {}", old.file.display(), on_side("old", old)),
        DiffLines::New(new) => format!("{} · {}", new.file.display(), on_side("new", new)),
        DiffLines::OldAndNew { old, new } if old.file == new.file => format!(
            "{} · {}, {}",
            new.file.display(),
            on_side("old", old),
            on_side("new", new)
        ),
        DiffLines::OldAndNew { old, new } => format!(
            "{} · {}, {} · {}",
            old.file.display(),
            on_side("old", old),
            new.file.display(),
            on_side("new", new)
        ),
    }
    .into()
}

trait LocationLabel {
    fn label(self) -> String;
}

impl LocationLabel for LineRange {
    fn label(self) -> String {
        match <[u32; 2]>::from(self) {
            [first, last] if first == last => format!("line {first}"),
            [first, last] => format!("lines {first}–{last}"),
        }
    }
}

impl LocationLabel for ColumnRange {
    fn label(self) -> String {
        match <[u32; 2]>::from(self) {
            [first, last] if first == last => format!("column {first}"),
            [first, last] => format!("columns {first}–{last}"),
        }
    }
}

fn image_region(region: &ImageRegion) -> String {
    let [x, y, width, height] = <[u32; 4]>::from(region.region);
    format!("{} {width}×{height} at ({x}, {y})", region.image)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CommentStage {
    Unsaved { last_saved: Option<String> },
    Saved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cancelled {
    Nothing,
    Discard,
    Restore(String),
}

pub struct AnnotationDraft {
    pub id: AnnotationId,
    anchor: DraftAnchor,
    pub comment: Entity<TextareaState>,
    stage: CommentStage,
}

impl AnnotationDraft {
    pub fn new(id: AnnotationId, anchor: DraftAnchor, comment: Entity<TextareaState>) -> Self {
        Self {
            id,
            anchor,
            comment,
            stage: CommentStage::Unsaved { last_saved: None },
        }
    }

    pub fn anchor(&self) -> &DraftAnchor {
        &self.anchor
    }

    pub fn move_to(&mut self, anchor: DraftAnchor) {
        self.anchor = anchor;
    }

    pub fn is_saved(&self) -> bool {
        self.stage == CommentStage::Saved
    }

    pub fn text(&self, cx: &App) -> String {
        self.comment.read(cx).value().to_string()
    }

    pub fn is_blank(&self, cx: &App) -> bool {
        self.comment.read(cx).value().trim().is_empty()
    }

    pub fn is_fresh_and_blank(&self, cx: &App) -> bool {
        matches!(self.stage, CommentStage::Unsaved { last_saved: None }) && self.is_blank(cx)
    }

    pub fn holds_unsaved_work(&self, cx: &App) -> bool {
        self.stage != CommentStage::Saved && !self.is_fresh_and_blank(cx)
    }

    pub fn can_save(&self, cx: &App) -> bool {
        self.stage != CommentStage::Saved && !self.is_blank(cx)
    }

    pub fn save(&mut self, cx: &App) -> bool {
        if !self.can_save(cx) {
            return false;
        }
        self.stage = CommentStage::Saved;
        true
    }

    pub fn edit(&mut self, cx: &App) -> bool {
        if self.stage != CommentStage::Saved {
            return false;
        }
        self.stage = CommentStage::Unsaved {
            last_saved: Some(self.text(cx)),
        };
        true
    }

    pub fn cancel(&mut self) -> Cancelled {
        match &self.stage {
            CommentStage::Saved => Cancelled::Nothing,
            CommentStage::Unsaved { last_saved: None } => Cancelled::Discard,
            CommentStage::Unsaved {
                last_saved: Some(saved),
            } => {
                let saved = saved.clone();
                self.stage = CommentStage::Saved;
                Cancelled::Restore(saved)
            }
        }
    }

    pub fn annotation(&self, cx: &App) -> Option<Annotation> {
        (self.stage == CommentStage::Saved).then(|| self.anchor.annotated(self.text(cx)))
    }
}

#[cfg(test)]
mod tests {
    use obelus_protocol::test_support::file_lines;

    use super::*;

    const RENAME: &str = "diff --git a/src/old.rs b/src/new.rs\nsimilarity index 80%\nrename from src/old.rs\nrename to src/new.rs\n--- a/src/old.rs\n+++ b/src/new.rs\n@@ -1,6 +1,6 @@\n a\n b\n c\n-d\n+D\n e\n f\n";

    const SOCKET: &str = include_str!("../../tests/fixtures/socket.patch");

    fn renamed_file() -> DiffFile {
        DiffFile::parse(RENAME).unwrap().remove(0)
    }

    fn socket_file() -> DiffFile {
        DiffFile::parse(SOCKET).unwrap().remove(0)
    }

    fn old_line(line: usize) -> DiffLinePosition {
        DiffLinePosition::new("src/socket.rs", DiffSide::Original, line)
    }

    fn new_line(line: usize) -> DiffLinePosition {
        DiffLinePosition::new("src/socket.rs", DiffSide::Modified, line)
    }

    fn across(from: DiffLinePosition, to: DiffLinePosition) -> DiffLineRange {
        DiffLineRange::new(from.path().clone(), from.side(), from.line(), to.line())
            .with_end_side(to.side())
    }

    fn refuses_no_line(_: &DiffLinePosition) -> bool {
        true
    }

    #[test]
    fn a_range_on_the_new_side_anchors_the_new_path_its_lines_and_quote() {
        let range = DiffLineRange::new("src/new.rs", DiffSide::Modified, 6, 4);

        let anchor = LineAnchor::of(&range, &renamed_file(), refuses_no_line)
            .unwrap()
            .quoting("D\ne\nf\n");

        assert_eq!(
            anchor.annotated("why".to_owned()),
            Annotation {
                anchor: Anchor::Diff(DiffLines::New(file_lines("src/new.rs", 4, 6))),
                quote: "D\ne\nf".to_owned(),
                comment: "why".to_owned(),
            }
        );
        assert_eq!(
            anchor.last_line(),
            &DiffLinePosition::new("src/new.rs", DiffSide::Modified, 6)
        );
        assert_eq!(anchor.location(), "src/new.rs · new lines 4–6");
    }

    #[test]
    fn a_range_on_the_old_side_of_a_renamed_file_anchors_the_old_path() {
        let range = DiffLineRange::new("src/new.rs", DiffSide::Original, 4, 4);

        let anchor = LineAnchor::of(&range, &renamed_file(), refuses_no_line)
            .unwrap()
            .quoting("d\r\n");

        assert_eq!(
            anchor.annotated("gone".to_owned()),
            Annotation {
                anchor: Anchor::Diff(DiffLines::Old(file_lines("src/old.rs", 4, 4))),
                quote: "d".to_owned(),
                comment: "gone".to_owned(),
            }
        );
        assert_eq!(
            anchor.last_line(),
            &DiffLinePosition::new("src/new.rs", DiffSide::Original, 4)
        );
        assert_eq!(anchor.location(), "src/old.rs · old line 4");
    }

    #[test]
    fn only_the_final_line_ending_is_left_out_of_the_quote() {
        let range = DiffLineRange::new("src/new.rs", DiffSide::Modified, 1, 2);

        let anchor = LineAnchor::of(&range, &renamed_file(), refuses_no_line)
            .unwrap()
            .quoting("a\n\n");

        assert_eq!(anchor.annotated(String::new()).quote, "a\n");
    }

    #[test]
    fn a_range_from_removed_to_added_lines_anchors_both_sides() {
        let anchor = LineAnchor::of(
            &across(old_line(4), new_line(7)),
            &socket_file(),
            refuses_no_line,
        )
        .unwrap();

        assert_eq!(
            anchor.annotated(String::new()).anchor,
            Anchor::Diff(DiffLines::OldAndNew {
                old: file_lines("src/socket.rs", 4, 5),
                new: file_lines("src/socket.rs", 4, 7),
            })
        );
        assert_eq!(anchor.last_line(), &new_line(7));
        assert_eq!(
            anchor.location(),
            "src/socket.rs · old lines 4–5, new lines 4–7"
        );
    }

    #[test]
    fn a_range_dragged_up_across_sides_anchors_the_same_lines_in_patch_order() {
        let downward = LineAnchor::of(
            &across(old_line(4), new_line(7)),
            &socket_file(),
            refuses_no_line,
        );

        let upward = LineAnchor::of(
            &across(new_line(7), old_line(4)),
            &socket_file(),
            refuses_no_line,
        );

        assert_eq!(upward, downward);
        assert_eq!(upward.unwrap().last_line(), &new_line(7));
    }

    #[test]
    fn a_context_line_in_a_range_across_sides_counts_on_the_new_side() {
        let anchor = LineAnchor::of(
            &across(new_line(3), old_line(5)),
            &socket_file(),
            refuses_no_line,
        )
        .unwrap();

        assert_eq!(
            anchor.annotated(String::new()).anchor,
            Anchor::Diff(DiffLines::OldAndNew {
                old: file_lines("src/socket.rs", 4, 5),
                new: file_lines("src/socket.rs", 3, 3),
            })
        );
        assert_eq!(anchor.last_line(), &old_line(5));
    }

    #[test]
    fn a_range_across_sides_of_a_renamed_file_locates_each_side_by_its_path() {
        let range = DiffLineRange::new("src/new.rs", DiffSide::Original, 4, 4)
            .with_end_side(DiffSide::Modified);

        let anchor = LineAnchor::of(&range, &renamed_file(), refuses_no_line).unwrap();

        assert_eq!(
            anchor.location(),
            "src/old.rs · old line 4, src/new.rs · new line 4"
        );
    }

    #[test]
    fn a_range_across_sides_ending_on_a_line_the_patch_lacks_anchors_nothing() {
        assert_eq!(
            LineAnchor::of(
                &across(old_line(4), new_line(30)),
                &socket_file(),
                refuses_no_line
            ),
            None
        );
    }

    #[test]
    fn every_line_of_an_anchor_across_sides_covers_both_ranges() {
        let anchor = LineAnchor::of(
            &across(old_line(5), new_line(5)),
            &socket_file(),
            refuses_no_line,
        )
        .unwrap();

        assert_eq!(
            anchor.every_line().collect::<Vec<_>>(),
            vec![old_line(5), new_line(4), new_line(5)]
        );
    }

    #[test]
    fn an_unchanged_line_between_removed_lines_of_a_range_across_sides_counts_on_both_sides() {
        let patch = "diff --git a/src/socket.rs b/src/socket.rs\n--- a/src/socket.rs\n+++ b/src/socket.rs\n@@ -1,3 +1,2 @@\n-a\n b\n-c\n+C\n";
        let file = DiffFile::parse(patch).unwrap().remove(0);

        let anchor =
            LineAnchor::of(&across(old_line(1), new_line(2)), &file, refuses_no_line).unwrap();

        assert_eq!(
            anchor.location(),
            "src/socket.rs · old lines 1–3, new lines 1–2"
        );
        assert_eq!(
            anchor.every_line().collect::<Vec<_>>(),
            vec![
                old_line(1),
                old_line(2),
                old_line(3),
                new_line(1),
                new_line(2)
            ]
        );
    }

    #[test]
    fn a_recorded_annotation_anchors_where_the_range_it_came_from_did() {
        let files = [renamed_file(), socket_file()];
        for (range, file) in [
            (
                DiffLineRange::new("src/new.rs", DiffSide::Modified, 4, 6),
                &files[0],
            ),
            (
                DiffLineRange::new("src/new.rs", DiffSide::Original, 4, 4),
                &files[0],
            ),
            (
                DiffLineRange::new("src/new.rs", DiffSide::Original, 4, 4)
                    .with_end_side(DiffSide::Modified),
                &files[0],
            ),
            (across(old_line(4), new_line(7)), &files[1]),
            (across(new_line(3), old_line(5)), &files[1]),
        ] {
            let anchor = LineAnchor::of(&range, file, refuses_no_line)
                .unwrap()
                .quoting("q");

            let recorded = anchor.annotated("why".to_owned());

            assert_eq!(
                LineAnchor::of_recorded(&recorded, &files, refuses_no_line),
                Some(anchor)
            );
        }
    }

    #[test]
    fn a_recorded_annotation_on_a_file_the_patch_does_not_touch_anchors_nothing() {
        let annotation = Annotation {
            anchor: Anchor::Diff(DiffLines::New(file_lines("src/elsewhere.rs", 1, 1))),
            quote: "a".to_owned(),
            comment: "lost".to_owned(),
        };

        assert_eq!(
            LineAnchor::of_recorded(&annotation, &[renamed_file()], refuses_no_line),
            None
        );
    }

    #[test]
    fn a_range_with_a_line_the_diff_does_not_carry_anchors_nothing() {
        let range = DiffLineRange::new("src/new.rs", DiffSide::Modified, 4, 6);
        let uncarried = DiffLinePosition::new("src/new.rs", DiffSide::Modified, 5);

        assert_eq!(
            LineAnchor::of(&range, &renamed_file(), |line| *line != uncarried),
            None
        );
    }

    #[test]
    fn a_recorded_annotation_on_a_line_the_diff_does_not_carry_anchors_nothing() {
        let annotation = Annotation {
            anchor: Anchor::Diff(DiffLines::New(file_lines("src/new.rs", 4, 6))),
            quote: "D\ne\nf".to_owned(),
            comment: "outside every hunk".to_owned(),
        };
        let uncarried = DiffLinePosition::new("src/new.rs", DiffSide::Modified, 5);

        assert_eq!(
            LineAnchor::of_recorded(&annotation, &[renamed_file()], |line| *line != uncarried),
            None
        );
    }

    #[test]
    fn a_recorded_annotation_on_a_file_anchors_nothing_in_a_diff() {
        let annotation = Annotation {
            anchor: Anchor::File(file_lines("src/new.rs", 1, 1).into()),
            quote: "a".to_owned(),
            comment: "doc comment".to_owned(),
        };

        assert_eq!(
            LineAnchor::of_recorded(&annotation, &[renamed_file()], refuses_no_line),
            None
        );
    }

    const EVERY_BLOCK: &str = include_str!("../../tests/fixtures/every-block.md");

    #[test]
    fn each_block_of_a_doc_anchors_its_file_source_lines_and_verbatim_source() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);
        let annotations: Vec<_> = (0..doc.blocks().len())
            .map(|block| {
                DocAnchor::of(
                    DocRef::block(block),
                    &doc,
                    Path::new("/repos/alpha/plan.md"),
                )
                .unwrap()
                .annotated("why".to_owned())
            })
            .map(|annotation| (annotation.anchor, annotation.quote))
            .collect();

        let on = |first, last, quote: &str| {
            (
                Anchor::File(file_lines("/repos/alpha/plan.md", first, last).into()),
                quote.to_owned(),
            )
        };
        assert_eq!(
            annotations,
            [
                on(1, 1, "# Release plan"),
                on(3, 3, "Ship the queue *before* the diff view."),
                on(5, 5, "- File sessions"),
                on(6, 6, "- Decide them"),
                on(8, 10, "```rust\nfn main() {}\n```"),
                on(
                    12,
                    14,
                    "| Step | Owner |\n| ---- | ----- |\n| Cut  | Ada   |"
                ),
                on(16, 16, "> Nothing ships on a Friday."),
            ]
        );
    }

    #[test]
    fn a_recorded_annotation_on_a_doc_anchors_the_block_it_came_from() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);
        let file = Path::new("/repos/alpha/plan.md");
        for block in 0..doc.blocks().len() {
            let anchor = DocAnchor::of(DocRef::block(block), &doc, file).unwrap();

            let recorded = anchor.annotated("why".to_owned());

            assert_eq!(DocAnchor::of_recorded(&recorded, &doc, file), Some(anchor));
        }
    }

    #[test]
    fn a_recorded_annotation_matching_no_block_or_on_another_file_anchors_nothing() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);
        let file = Path::new("/repos/alpha/plan.md");
        let on = |file: &str, first, last| Annotation {
            anchor: Anchor::File(file_lines(file, first, last).into()),
            quote: "q".to_owned(),
            comment: "lost".to_owned(),
        };

        assert_eq!(
            DocAnchor::of_recorded(&on("/repos/alpha/plan.md", 3, 5), &doc, file),
            None
        );
        assert_eq!(
            DocAnchor::of_recorded(&on("/repos/alpha/other.md", 3, 3), &doc, file),
            None
        );
        assert_eq!(
            DocAnchor::of_recorded(
                &Annotation {
                    anchor: Anchor::Diff(DiffLines::New(file_lines("/repos/alpha/plan.md", 3, 3))),
                    ..on("", 1, 1)
                },
                &doc,
                file
            ),
            None
        );
    }

    #[test]
    fn a_rule_or_a_block_past_the_end_anchors_nothing() {
        let doc = MarkdownDoc::parse("Before.\n\n---\n");

        assert_eq!(
            DocAnchor::of(DocRef::block(1), &doc, Path::new("doc.md")),
            None
        );
        assert_eq!(
            DocAnchor::of(DocRef::block(2), &doc, Path::new("doc.md")),
            None
        );
    }

    const TABLE: usize = 5;

    fn narrowed(file: &str, line: u32, columns: [u32; 2]) -> Anchor {
        Anchor::File(FileSpan::narrowed_to_columns(file_lines(file, line, line), columns).unwrap())
    }

    #[test]
    fn a_table_cell_anchors_its_row_line_narrowed_to_the_cell_columns_and_quotes_the_cell() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);

        let annotation = DocAnchor::of(
            DocRef::cell(TABLE, 1, 1),
            &doc,
            Path::new("/repos/alpha/plan.md"),
        )
        .unwrap()
        .annotated("who else?".to_owned());

        assert_eq!(
            (annotation.anchor, annotation.quote),
            (
                narrowed("/repos/alpha/plan.md", 14, [10, 12]),
                "Ada".to_owned()
            )
        );
    }

    #[test]
    fn a_recorded_annotation_on_a_cell_anchors_that_cell_of_its_table() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);
        let file = Path::new("/repos/alpha/plan.md");
        for doc_ref in [
            DocRef::cell(TABLE, 0, 0),
            DocRef::cell(TABLE, 0, 1),
            DocRef::cell(TABLE, 1, 0),
            DocRef::cell(TABLE, 1, 1),
        ] {
            let anchor = DocAnchor::of(doc_ref, &doc, file).unwrap();

            let recorded = anchor.annotated("why".to_owned());

            assert_eq!(DocAnchor::of_recorded(&recorded, &doc, file), Some(anchor));
        }
    }

    #[test]
    fn a_cell_past_the_table_or_columns_matching_no_cell_anchor_nothing() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);
        let file = Path::new("/repos/alpha/plan.md");
        let recorded = |anchor| Annotation {
            anchor,
            quote: "Ada".to_owned(),
            comment: "lost".to_owned(),
        };

        assert_eq!(DocAnchor::of(DocRef::cell(TABLE, 2, 0), &doc, file), None);
        assert_eq!(DocAnchor::of(DocRef::cell(TABLE, 0, 2), &doc, file), None);
        assert_eq!(DocAnchor::of(DocRef::cell(1, 0, 0), &doc, file), None);
        assert_eq!(
            DocAnchor::of_recorded(
                &recorded(narrowed("/repos/alpha/plan.md", 14, [10, 11])),
                &doc,
                file
            ),
            None
        );
        assert_eq!(
            DocAnchor::of_recorded(
                &recorded(narrowed("/repos/alpha/other.md", 14, [10, 12])),
                &doc,
                file
            ),
            None
        );
    }

    #[test]
    fn a_recorded_annotation_on_a_cell_is_located_by_its_line_and_columns() {
        let annotation = Annotation {
            anchor: narrowed("/repo/doc.md", 14, [10, 12]),
            quote: "Ada".to_owned(),
            comment: "why".to_owned(),
        };

        assert_eq!(
            recorded_location(&annotation),
            "/repo/doc.md · line 14, columns 10–12"
        );
    }

    #[test]
    fn a_cell_is_located_by_its_column_header_and_its_row_below_the_header() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);
        let file = Path::new("/repos/alpha/plan.md");
        let location = |doc_ref| DocAnchor::of(doc_ref, &doc, file).unwrap().location(&doc);

        assert_eq!(
            [
                location(DocRef::cell(TABLE, 0, 1)),
                location(DocRef::cell(TABLE, 1, 0)),
                location(DocRef::cell(TABLE, 1, 1)),
                location(DocRef::block(TABLE)),
            ],
            [
                Some("Owner · header".into()),
                Some("Step · row 1".into()),
                Some("Owner · row 1".into()),
                None,
            ]
        );
    }

    #[test]
    fn a_cell_under_a_blank_header_is_located_by_its_column_number() {
        let doc = MarkdownDoc::parse("| Step |   |\n| --- | --- |\n| Cut | Ada |\n");
        let anchor = DocAnchor::of(DocRef::cell(0, 1, 1), &doc, Path::new("doc.md")).unwrap();

        assert_eq!(anchor.location(&doc), Some("column 2 · row 1".into()));
    }

    #[test]
    fn a_front_matter_cell_is_located_by_its_row_key_and_anchors_across_its_written_lines() {
        let doc = MarkdownDoc::parse("---\nDate: 2026-12-18\nauthors:\n  - Ada\n  - Grace\n---\n");
        let file = Path::new("/repos/alpha/plan.md");
        let anchor = DocAnchor::of(DocRef::cell(0, 1, 1), &doc, file).unwrap();

        assert_eq!(anchor.location(&doc), Some("column 2 · authors".into()));
        assert_eq!(
            cell_span(&doc.blocks()[0].table.as_ref().unwrap().rows[1][1], file).map(|span| (
                <[u32; 2]>::from(span.lines().lines),
                span.columns().map(<[u32; 2]>::from)
            )),
            Some(([4, 5], Some([3, 9])))
        );
        assert_eq!(
            cell_spanning(
                &cell_span(&doc.blocks()[0].table.as_ref().unwrap().rows[1][1], file).unwrap(),
                &doc,
                file
            ),
            Some(DocRef::cell(0, 1, 1))
        );
    }

    const IMAGES: &str = "# Shots\n\n![the queue](shots/queue.png)\n\n| Before | After |\n| --- | --- |\n| ![old](shots/old.png) | ![new][n] |\n\n[n]: shots/new.png\n";

    fn region(region: [u32; 4]) -> PixelRegion {
        PixelRegion::try_from(region).unwrap()
    }

    fn image_in(doc: &MarkdownDoc, doc_ref: DocRef) -> DocImage {
        doc.resolve(doc_ref).unwrap().images().all()[0].clone()
    }

    #[test]
    fn a_region_of_an_image_anchors_the_lines_of_the_block_holding_it_and_quotes_the_image() {
        let doc = MarkdownDoc::parse(IMAGES);
        let file = Path::new("/repos/alpha/shots.md");
        let on_region = |doc_ref: DocRef| {
            let image = image_in(&doc, doc_ref);
            DocAnchor::on_image_region(
                doc_ref.block,
                &image,
                region([40, 120, 300, 80]),
                &doc,
                file,
            )
            .unwrap()
        };

        let standalone = on_region(DocRef::block(1));
        let in_a_cell = on_region(DocRef::cell(2, 1, 1));

        let expected = |lines: [u32; 2], image: &str, quote: &str| Annotation {
            anchor: Anchor::File(FileSpan::narrowed_to_image_region(
                FileLines {
                    file: file.to_owned(),
                    lines: LineRange::try_from(lines).unwrap(),
                },
                ImageRegion {
                    image: image.to_owned(),
                    region: region([40, 120, 300, 80]),
                },
            )),
            quote: quote.to_owned(),
            comment: "why".to_owned(),
        };
        assert_eq!(
            standalone.annotated("why".to_owned()),
            expected([3, 3], "shots/queue.png", "![the queue](shots/queue.png)")
        );
        assert_eq!(standalone.doc_ref(), DocRef::block(1));
        assert_eq!(
            in_a_cell.annotated("why".to_owned()),
            expected([5, 7], "shots/new.png", "![new][n]")
        );
        assert_eq!(in_a_cell.doc_ref(), DocRef::block(2));
    }

    #[test]
    fn a_recorded_annotation_on_an_image_region_anchors_the_block_holding_the_image() {
        let doc = MarkdownDoc::parse(IMAGES);
        let file = Path::new("/repos/alpha/shots.md");
        let image = image_in(&doc, DocRef::block(1));
        let anchor =
            DocAnchor::on_image_region(1, &image, region([0, 0, 1, 1]), &doc, file).unwrap();

        let recorded = anchor.annotated("why".to_owned());

        assert_eq!(DocAnchor::of_recorded(&recorded, &doc, file), Some(anchor));
        assert_eq!(
            recorded_location(&recorded),
            "/repos/alpha/shots.md · line 3, shots/queue.png 1×1 at (0, 0)"
        );
    }

    #[test]
    fn a_recorded_annotation_on_a_file_is_located_by_its_file_and_lines() {
        let annotation = Annotation {
            anchor: Anchor::File(file_lines("/repo/doc.md", 3, 5).into()),
            quote: "a".to_owned(),
            comment: "why".to_owned(),
        };

        assert_eq!(recorded_location(&annotation), "/repo/doc.md · lines 3–5");
    }
}
