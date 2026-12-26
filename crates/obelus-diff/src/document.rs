use std::{ops::Range, sync::Arc};

use gpui_kit::component::ThemeColor;
use gpui_kit::{Hsla, SharedString};

use super::parser::DiffParseError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiffSide {
    Original,
    Modified,
}

impl DiffSide {
    pub(crate) fn other(self) -> Self {
        match self {
            Self::Original => Self::Modified,
            Self::Modified => Self::Original,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Original => "Original",
            Self::Modified => "Modified",
        }
    }

    pub fn change_color(self, theme: &ThemeColor) -> Hsla {
        match self {
            Self::Original => theme.danger,
            Self::Modified => theme.success,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct LineId {
    pub(crate) file: usize,
    pub(crate) side: DiffSide,
    pub(crate) ix: usize,
}

impl LineId {
    pub(crate) fn representing(
        file: usize,
        original: Option<usize>,
        modified: Option<usize>,
    ) -> Option<Self> {
        let (side, ix) = match (original, modified) {
            (_, Some(ix)) => (DiffSide::Modified, ix),
            (Some(ix), None) => (DiffSide::Original, ix),
            (None, None) => return None,
        };
        Some(Self { file, side, ix })
    }

    pub(crate) fn position(self, files: &[DiffFile]) -> DiffLinePosition {
        let file = &files[self.file];
        DiffLinePosition::new(
            file.path().clone(),
            self.side,
            file.line_number(self.side, self.ix),
        )
    }

    pub(crate) fn source_line(self, files: &[DiffFile]) -> &SourceLine {
        &files[self.file].lines(self.side)[self.ix]
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DiffLinePosition {
    path: SharedString,
    side: DiffSide,
    line: usize,
}

impl DiffLinePosition {
    pub fn new(path: impl Into<SharedString>, side: DiffSide, line: usize) -> Self {
        Self {
            path: path.into(),
            side,
            line: line.max(1),
        }
    }
    pub fn path(&self) -> &SharedString {
        &self.path
    }
    pub fn side(&self) -> DiffSide {
        self.side
    }
    pub fn line(&self) -> usize {
        self.line
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLineRange {
    path: SharedString,
    side: DiffSide,
    start: usize,
    end_side: DiffSide,
    end: usize,
}

impl DiffLineRange {
    pub fn new(path: impl Into<SharedString>, side: DiffSide, start: usize, end: usize) -> Self {
        Self {
            path: path.into(),
            side,
            start: start.max(1),
            end_side: side,
            end: end.max(1),
        }
    }
    pub fn single(position: DiffLinePosition) -> Self {
        Self::new(position.path, position.side, position.line, position.line)
    }
    pub(crate) fn between(anchor: &DiffLinePosition, cursor: &DiffLinePosition) -> Self {
        if anchor.side() == cursor.side() {
            Self::new(
                cursor.path().clone(),
                cursor.side(),
                anchor.line().min(cursor.line()),
                anchor.line().max(cursor.line()),
            )
        } else {
            Self::new(
                cursor.path().clone(),
                anchor.side(),
                anchor.line(),
                cursor.line(),
            )
            .with_end_side(cursor.side())
        }
    }
    pub fn with_end_side(mut self, side: DiffSide) -> Self {
        self.end_side = side;
        self
    }
    pub fn path(&self) -> &SharedString {
        &self.path
    }
    pub fn side(&self) -> DiffSide {
        self.side
    }
    pub fn start(&self) -> usize {
        self.start
    }
    pub fn end_side(&self) -> DiffSide {
        self.end_side
    }
    pub fn end(&self) -> usize {
        self.end
    }
    pub fn start_position(&self) -> DiffLinePosition {
        DiffLinePosition::new(self.path.clone(), self.side, self.start)
    }
    pub fn end_position(&self) -> DiffLinePosition {
        DiffLinePosition::new(self.path.clone(), self.end_side, self.end)
    }
    pub(crate) fn is_single_side(&self) -> bool {
        self.side == self.end_side
    }
}

#[derive(Debug)]
pub(crate) struct SourceLine {
    line_number: usize,
    text: SharedString,
    display: SharedString,
    counterpart: Option<usize>,
    display_tabs: Vec<DisplayTab>,
    source: Range<usize>,
    content_end: usize,
}

#[derive(Debug)]
struct DisplayTab {
    source_offset: usize,
    display_offset: usize,
    width: usize,
}

impl SourceLine {
    pub(crate) fn line_number(&self) -> usize {
        self.line_number
    }
    pub(crate) fn text(&self) -> &SharedString {
        &self.text
    }
    pub(crate) fn display(&self) -> &SharedString {
        &self.display
    }
    pub(crate) fn counterpart(&self) -> Option<usize> {
        self.counterpart
    }
    pub(crate) fn source(&self) -> Range<usize> {
        self.source.clone()
    }
    pub(crate) fn content_end(&self) -> usize {
        self.content_end
    }

    pub(crate) fn source_offset(&self, display_offset: usize) -> usize {
        let display_offset = display_offset.min(self.display.len());
        let preceding = self
            .display_tabs
            .partition_point(|tab| tab.display_offset <= display_offset);
        let Some(tab) = preceding.checked_sub(1).map(|ix| &self.display_tabs[ix]) else {
            return display_offset;
        };
        if display_offset < tab.display_offset + tab.width {
            tab.source_offset
        } else {
            display_offset - (tab.display_offset + tab.width - tab.source_offset - 1)
        }
    }
    pub(crate) fn display_range(&self, source: Range<usize>) -> Range<usize> {
        self.display_offset(source.start)..self.display_offset(source.end)
    }

    fn display_offset(&self, source_offset: usize) -> usize {
        let source_offset = source_offset.min(self.text.len());
        let preceding = self
            .display_tabs
            .partition_point(|tab| tab.source_offset < source_offset);
        let expansion = preceding.checked_sub(1).map_or(0, |ix| {
            let tab = &self.display_tabs[ix];
            tab.display_offset + tab.width - tab.source_offset - 1
        });
        source_offset + expansion
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LinePair {
    original: Option<usize>,
    modified: Option<usize>,
    changed: bool,
}

impl LinePair {
    pub(crate) fn new(original: Option<usize>, modified: Option<usize>, changed: bool) -> Self {
        Self {
            original,
            modified,
            changed,
        }
    }
    pub(crate) fn original(&self) -> Option<usize> {
        self.original
    }
    pub(crate) fn modified(&self) -> Option<usize> {
        self.modified
    }
    pub(crate) fn is_changed(&self) -> bool {
        self.changed
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Hunk {
    pairs: Range<usize>,
    original: Range<usize>,
    modified: Range<usize>,
    label: SharedString,
}

impl Hunk {
    pub(crate) fn new(
        pairs: Range<usize>,
        original: Range<usize>,
        modified: Range<usize>,
        label: SharedString,
    ) -> Self {
        Self {
            pairs,
            original,
            modified,
            label,
        }
    }
    pub(crate) fn pairs(&self) -> Range<usize> {
        self.pairs.clone()
    }
    pub(crate) fn lines(&self, side: DiffSide) -> Range<usize> {
        match side {
            DiffSide::Original => self.original.clone(),
            DiffSide::Modified => self.modified.clone(),
        }
    }
    pub(crate) fn label(&self) -> &SharedString {
        &self.label
    }
}

#[derive(Default)]
pub(crate) struct FileSide {
    path: Option<SharedString>,
    source: SharedString,
    lines: Vec<SourceLine>,
}

impl FileSide {
    pub(crate) fn new(
        path: Option<SharedString>,
        source: String,
        lines: impl IntoIterator<Item = (usize, Range<usize>)>,
    ) -> Self {
        let lines = lines
            .into_iter()
            .map(|(line_number, range)| source_line(&source, range, line_number))
            .collect();
        Self {
            path,
            source: source.into(),
            lines,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DiffFileStatus {
    Added,
    Deleted,
    Modified,
    Renamed,
    Copied,
    Unchanged,
}

impl DiffFileStatus {
    pub(crate) fn label(self) -> Option<&'static str> {
        match self {
            Self::Added => Some("Added file"),
            Self::Deleted => Some("Deleted file"),
            Self::Renamed => Some("Renamed"),
            Self::Copied => Some("Copied"),
            Self::Modified | Self::Unchanged => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PatchLine {
    original: Option<usize>,
    modified: Option<usize>,
}

impl PatchLine {
    pub(crate) fn line(&self, side: DiffSide) -> Option<usize> {
        match side {
            DiffSide::Original => self.original,
            DiffSide::Modified => self.modified,
        }
    }
}

struct DocumentInner {
    path: SharedString,
    status: DiffFileStatus,
    original: FileSide,
    modified: FileSide,
    pairs: Vec<LinePair>,
    hunks: Vec<Hunk>,
    additions: usize,
    deletions: usize,
    extended_headers: Vec<SharedString>,
    binary: bool,
    line_number_digits: usize,
    patch_lines: Vec<PatchLine>,
    patch_ixs: [Vec<usize>; 2],
}

#[derive(Clone)]
pub struct DiffFile {
    inner: Arc<DocumentInner>,
}

impl DiffFile {
    pub fn parse(patch: &str) -> Result<Vec<Self>, DiffParseError> {
        super::parser::parse(patch)
    }

    pub(crate) fn new(
        status: DiffFileStatus,
        mut original: FileSide,
        mut modified: FileSide,
        pairs: Vec<LinePair>,
        hunks: Vec<Hunk>,
        extended_headers: Vec<SharedString>,
        binary: bool,
    ) -> Self {
        let (mut additions, mut deletions) = (0, 0);
        for pair in &pairs {
            if pair.changed {
                additions += usize::from(pair.modified.is_some());
                deletions += usize::from(pair.original.is_some());
            }
            if let (Some(old), Some(new)) = (pair.original, pair.modified) {
                original.lines[old].counterpart = Some(new);
                modified.lines[new].counterpart = Some(old);
            }
        }
        let widest = [&original, &modified]
            .iter()
            .filter_map(|side| side.lines.last())
            .map(|line| line.line_number)
            .max()
            .unwrap_or(1);
        let path = modified
            .path
            .clone()
            .or_else(|| original.path.clone())
            .unwrap_or_default();
        let (patch_lines, patch_ixs) = patch_order(&pairs, &hunks, &original, &modified);
        Self {
            inner: Arc::new(DocumentInner {
                path,
                status,
                original,
                modified,
                pairs,
                hunks,
                additions,
                deletions,
                extended_headers,
                binary,
                line_number_digits: widest.max(1).ilog10() as usize + 1,
                patch_lines,
                patch_ixs,
            }),
        }
    }

    pub fn status(&self) -> DiffFileStatus {
        self.inner.status
    }

    pub fn path(&self) -> &SharedString {
        &self.inner.path
    }
    pub fn original_path(&self) -> Option<&SharedString> {
        self.inner.original.path.as_ref()
    }
    pub fn modified_path(&self) -> Option<&SharedString> {
        self.inner.modified.path.as_ref()
    }
    pub fn path_on(&self, side: DiffSide) -> &SharedString {
        let path_on_side = match side {
            DiffSide::Original => self.original_path(),
            DiffSide::Modified => self.modified_path(),
        };
        path_on_side.unwrap_or(self.path())
    }
    pub(crate) fn extended_headers(&self) -> &[SharedString] {
        &self.inner.extended_headers
    }
    pub(crate) fn is_binary(&self) -> bool {
        self.inner.binary
    }
    pub fn additions(&self) -> usize {
        self.inner.additions
    }
    pub fn deletions(&self) -> usize {
        self.inner.deletions
    }
    pub fn has_changes(&self) -> bool {
        self.additions() > 0
            || self.deletions() > 0
            || !self.inner.extended_headers.is_empty()
            || self.inner.binary
            || self.original_path().is_none()
            || self.modified_path().is_none()
    }

    pub(crate) fn is_single_column(&self) -> bool {
        self.status() == DiffFileStatus::Unchanged
    }
    pub fn source_lines(&self) -> impl Iterator<Item = (DiffLinePosition, &SharedString)> + '_ {
        self.patch_lines().iter().filter_map(|line| {
            let (side, ix) = match (line.line(DiffSide::Modified), line.line(DiffSide::Original)) {
                (Some(ix), _) => (DiffSide::Modified, ix),
                (None, Some(ix)) => (DiffSide::Original, ix),
                (None, None) => return None,
            };
            let source = &self.lines(side)[ix];
            Some((
                DiffLinePosition::new(self.path().clone(), side, source.line_number()),
                source.text(),
            ))
        })
    }

    pub(crate) fn lines_count(&self, side: DiffSide) -> usize {
        self.lines(side).len()
    }

    pub(crate) fn text_for_lines(&self, side: DiffSide, start: usize, end: usize) -> String {
        let lines = self.lines(side);
        let start_ix = lines.partition_point(|line| line.line_number < start);
        let end_ix = lines.partition_point(|line| line.line_number <= end);
        let selected = &lines[start_ix..end_ix];
        let (Some(first), Some(last)) = (selected.first(), selected.last()) else {
            return String::new();
        };
        self.source(side)[first.source.start..last.source.end].to_owned()
    }

    pub(crate) fn line_number(&self, side: DiffSide, index: usize) -> usize {
        self.lines(side)[index].line_number
    }
    pub(crate) fn line_index(&self, side: DiffSide, line: usize) -> Option<usize> {
        self.lines(side)
            .binary_search_by_key(&line, |source| source.line_number)
            .ok()
    }

    pub(crate) fn pairs(&self) -> &[LinePair] {
        &self.inner.pairs
    }
    pub(crate) fn hunks(&self) -> &[Hunk] {
        &self.inner.hunks
    }
    pub(crate) fn line_number_digits(&self) -> usize {
        self.inner.line_number_digits
    }

    pub(crate) fn patch_lines(&self) -> &[PatchLine] {
        &self.inner.patch_lines
    }
    pub(crate) fn patch_ix(&self, side: DiffSide, ix: usize) -> usize {
        self.inner.patch_ixs[side as usize][ix]
    }

    pub(crate) fn side_path(&self, side: DiffSide) -> Option<&SharedString> {
        self.side(side).path.as_ref()
    }

    fn side(&self, side: DiffSide) -> &FileSide {
        match side {
            DiffSide::Original => &self.inner.original,
            DiffSide::Modified => &self.inner.modified,
        }
    }
    pub(crate) fn lines(&self, side: DiffSide) -> &[SourceLine] {
        &self.side(side).lines
    }
    pub(crate) fn source(&self, side: DiffSide) -> &str {
        &self.side(side).source
    }
    pub(crate) fn line_ending(&self, side: DiffSide, ix: usize) -> &str {
        let line = &self.lines(side)[ix];
        &self.source(side)[line.content_end()..line.source().end]
    }
    pub(crate) fn has_line_ending_change(
        &self,
        side: DiffSide,
        ix: usize,
        opposite: Option<usize>,
    ) -> bool {
        opposite.is_some_and(|opposite| {
            let other_side = side.other();
            self.lines(side)[ix].text() == self.lines(other_side)[opposite].text()
                && self.line_ending(side, ix) != self.line_ending(other_side, opposite)
        })
    }
}

fn patch_order(
    pairs: &[LinePair],
    hunks: &[Hunk],
    original: &FileSide,
    modified: &FileSide,
) -> (Vec<PatchLine>, [Vec<usize>; 2]) {
    let mut lines = Vec::with_capacity(pairs.len());
    let mut ixs = [vec![0; original.lines.len()], vec![0; modified.lines.len()]];
    let whole_file = hunks.is_empty().then_some(0..pairs.len());
    for range in whole_file.into_iter().chain(hunks.iter().map(Hunk::pairs)) {
        let mut ix = range.start;
        while ix < range.end {
            if !pairs[ix].changed {
                let pair = pairs[ix];
                lines.push(PatchLine {
                    original: pair.original,
                    modified: pair.modified,
                });
                ix += 1;
                continue;
            }
            let start = ix;
            while ix < range.end && pairs[ix].changed {
                ix += 1;
            }
            for pair in &pairs[start..ix] {
                if let Some(line) = pair.original {
                    lines.push(PatchLine {
                        original: Some(line),
                        modified: None,
                    });
                }
            }
            for pair in &pairs[start..ix] {
                if let Some(line) = pair.modified {
                    lines.push(PatchLine {
                        original: None,
                        modified: Some(line),
                    });
                }
            }
        }
    }
    for (patch_ix, line) in lines.iter().enumerate() {
        if let Some(ix) = line.original {
            ixs[0][ix] = patch_ix;
        }
        if let Some(ix) = line.modified {
            ixs[1][ix] = patch_ix;
        }
    }
    (lines, ixs)
}

fn source_line(source: &str, range: Range<usize>, line_number: usize) -> SourceLine {
    let raw = &source[range.clone()];
    let content = match raw.strip_suffix('\n') {
        Some(content) => content.strip_suffix('\r').unwrap_or(content),
        None => raw,
    };
    let text = SharedString::from(content.to_owned());
    let (display, display_tabs): (SharedString, Vec<DisplayTab>) = if content.contains('\t') {
        let mut display = String::with_capacity(content.len());
        let mut display_tabs = Vec::new();
        let mut column = 0;
        for (ix, ch) in content.char_indices() {
            if ch == '\t' {
                let spaces = 4 - column % 4;
                display_tabs.push(DisplayTab {
                    source_offset: ix,
                    display_offset: display.len(),
                    width: spaces,
                });
                for _ in 0..spaces {
                    display.push(' ');
                }
                column += spaces;
            } else {
                display.push(ch);
                column += 1;
            }
        }
        (display.into(), display_tabs)
    } else {
        (text.clone(), Vec::new())
    };
    SourceLine {
        line_number,
        text,
        display,
        counterpart: None,
        display_tabs,
        content_end: range.start + content.len(),
        source: range,
    }
}

#[cfg(test)]
pub(crate) fn source_lines(text: &str) -> Vec<SourceLine> {
    let mut offset = 0;
    text.split_inclusive('\n')
        .enumerate()
        .map(|(index, line)| {
            let range = offset..offset + line.len();
            offset = range.end;
            source_line(text, range, index + 1)
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod fixture {
    use similar::{ChangeTag, TextDiff};

    use super::DiffFile;

    fn quoted(name: &str) -> String {
        format!(
            "\"{}\"",
            name.replace('\\', "\\\\")
                .replace('\"', "\\\"")
                .replace('\n', "\\n")
                .replace('\r', "\\r")
                .replace('\t', "\\t")
        )
    }

    pub(crate) fn document(
        original: Option<(&str, &str)>,
        modified: Option<(&str, &str)>,
    ) -> DiffFile {
        let old = original.map_or("", |(_, text)| text);
        let new = modified.map_or("", |(_, text)| text);
        let old_lines: Vec<&str> = old.split_inclusive('\n').collect();
        let new_lines: Vec<&str> = new.split_inclusive('\n').collect();
        let old_name = original.map_or_else(|| "/dev/null".to_owned(), |(name, _)| quoted(name));
        let new_name = modified.map_or_else(|| "/dev/null".to_owned(), |(name, _)| quoted(name));
        let diff = TextDiff::from_slices(&old_lines, &new_lines);
        let mut patch = format!("--- {old_name}\n+++ {new_name}\n");
        if !old_lines.is_empty() || !new_lines.is_empty() {
            patch.push_str(&format!(
                "@@ -{},{} +{},{} @@\n",
                usize::from(!old_lines.is_empty()),
                old_lines.len(),
                usize::from(!new_lines.is_empty()),
                new_lines.len()
            ));
            for op in diff.ops() {
                for change in diff.iter_changes(op) {
                    patch.push(match change.tag() {
                        ChangeTag::Equal => ' ',
                        ChangeTag::Delete => '-',
                        ChangeTag::Insert => '+',
                    });
                    patch.push_str(change.value());
                    if !change.value().ends_with('\n') {
                        patch.push_str("\n\\ No newline at end of file\n");
                    }
                }
            }
        }
        if original.is_none() {
            patch.insert_str(0, "diff --git a/fixture b/fixture\nnew file mode 100644\n");
        } else if modified.is_none() {
            patch.insert_str(
                0,
                "diff --git a/fixture b/fixture\ndeleted file mode 100644\n",
            );
        }
        let mut document = DiffFile::parse(&patch)
            .unwrap_or_else(|error| panic!("invalid fixture patch: {error}\n{patch}"))
            .remove(0);
        std::sync::Arc::get_mut(&mut document.inner)
            .unwrap()
            .hunks
            .clear();
        document
    }

    pub(crate) fn modified(name: &str, original: &str, modified: &str) -> DiffFile {
        document(Some((name, original)), Some((name, modified)))
    }
}

#[cfg(test)]
mod tests {
    use super::{fixture, *};

    #[test]
    fn comparison_preserves_source_and_alignment() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<DiffFile>();
        let doc = fixture::modified(
            "a.rs",
            "same\r\n旧值\r\nremoved\r\ntail",
            "same\r\n新值\r\ntail\r\n",
        );
        assert_eq!((doc.additions(), doc.deletions()), (2, 3));
        assert_eq!(
            doc.inner.pairs.first().unwrap(),
            &LinePair {
                original: Some(0),
                modified: Some(0),
                changed: false
            }
        );
        for side in [DiffSide::Original, DiffSide::Modified] {
            assert_eq!(doc.text_for_lines(side, 1, usize::MAX), doc.source(side));
        }
        let same = fixture::modified("empty", "", "");
        assert!(!same.has_changes());
        assert_eq!(same.lines_count(DiffSide::Original), 0);
        let added = fixture::document(None, Some(("new", "one\n\n")));
        assert_eq!((added.additions(), added.deletions()), (2, 0));
        assert!(added.inner.pairs.iter().all(|p| p.original.is_none()));
        let deleted = fixture::document(Some(("old", "one\n")), None);
        assert_eq!((deleted.additions(), deleted.deletions()), (0, 1));
        assert!(fixture::document(None, Some(("empty", ""))).has_changes());
    }

    #[test]
    fn alignment_covers_each_source_line_once() {
        for (old, new) in [
            ("one\ntwo\n", "one\ninserted\ntwo\n"),
            ("one\nremoved\ntwo\n", "one\ntwo\n"),
            ("old one\nold two\n", "new one\n"),
            (
                "repeat\nold\nrepeat\nsame\nold again\n",
                "repeat\nnew\nrepeat\nsame\nnew again\n",
            ),
            ("same\n", "same\r\n"),
            ("same\n", "same"),
            ("a\rb", "a\rc"),
            ("a\rb\nlast\r", "a\rc\nlast\r\n"),
            ("", "\n"),
            ("\n", ""),
        ] {
            let doc = fixture::modified("a.txt", old, new);
            assert_eq!(
                doc.inner
                    .pairs
                    .iter()
                    .filter_map(|pair| pair.original)
                    .collect::<Vec<_>>(),
                (0..doc.lines_count(DiffSide::Original)).collect::<Vec<_>>()
            );
            assert_eq!(
                doc.inner
                    .pairs
                    .iter()
                    .filter_map(|pair| pair.modified)
                    .collect::<Vec<_>>(),
                (0..doc.lines_count(DiffSide::Modified)).collect::<Vec<_>>()
            );
            assert_eq!(
                doc.deletions(),
                doc.inner
                    .pairs
                    .iter()
                    .filter(|pair| pair.changed && pair.original.is_some())
                    .count()
            );
            assert_eq!(
                doc.additions(),
                doc.inner
                    .pairs
                    .iter()
                    .filter(|pair| pair.changed && pair.modified.is_some())
                    .count()
            );
            assert!(doc.has_changes());
            for pair in &doc.inner.pairs {
                if !pair.changed {
                    let old_line = &doc.lines(DiffSide::Original)[pair.original.unwrap()];
                    let new_line = &doc.lines(DiffSide::Modified)[pair.modified.unwrap()];
                    assert_eq!(&old[old_line.source.clone()], &new[new_line.source.clone()]);
                }
            }
        }
        let doc = fixture::modified("a.txt", "same\nold\ntail\n", "same\nnew\nextra\ntail\n");
        assert_eq!(
            doc.inner.pairs[1],
            LinePair {
                original: Some(1),
                modified: Some(1),
                changed: true
            }
        );
        assert_eq!(
            doc.inner.pairs[2],
            LinePair {
                original: None,
                modified: Some(2),
                changed: true
            }
        );
        assert_eq!(doc.text_for_lines(DiffSide::Modified, 2, 3), "new\nextra\n");
        assert_eq!(doc.text_for_lines(DiffSide::Original, 99, 100), "");
        let bare_cr = fixture::modified("a.txt", "a\rb", "a\rb");
        assert!(!bare_cr.has_changes());
        assert_eq!(bare_cr.lines_count(DiffSide::Original), 1);
        assert_eq!(bare_cr.inner.pairs.len(), 1);
    }

    #[test]
    fn source_display_mapping_preserves_tabs_and_unicode() {
        let lines = source_lines("é\t中\t\r\nlast\r");
        let first = &lines[0];
        assert_eq!(first.text.as_str(), "é\t中\t");
        assert_eq!(first.display.as_str(), "é   中   ");
        assert_eq!(first.source, 0..9);
        assert_eq!(first.content_end, 7);
        assert_eq!(first.display_tabs.len(), 2);
        assert_eq!(first.display_range(2..3), 2..5);
        assert_eq!(first.display_range(6..7), 8..11);
        assert_eq!(
            first.display_range(0..first.text.len()),
            0..first.display.len()
        );
        for offset in 2..5 {
            assert_eq!(first.source_offset(offset), 2);
        }
        assert_eq!(first.source_offset(5), 3);
        assert_eq!(first.source_offset(first.display.len()), first.text.len());
        assert_eq!(first.source_offset(usize::MAX), first.text.len());
        assert_eq!(lines[1].text.as_str(), "last\r");
        assert!(lines[1].display_tabs.is_empty());
        assert_eq!(lines[1].source_offset(2), 2);
        assert_eq!(lines[1].source_offset(usize::MAX), lines[1].text.len());
        assert_eq!(lines[1].display_range(1..4), 1..4);
        let plain_unicode = source_lines("中é");
        assert!(plain_unicode[0].display_tabs.is_empty());
        assert_eq!(plain_unicode[0].display_range(3..5), 3..5);
        assert_eq!(plain_unicode[0].source_offset(3), 3);
        assert!(source_lines("").is_empty());
        assert_eq!(source_lines("\n").len(), 1);
        for (display_offset, source_offset) in
            [0, 1, 2, 2, 2, 3, 4, 5, 6, 6, 6, 7].into_iter().enumerate()
        {
            assert_eq!(first.source_offset(display_offset), source_offset);
        }
        for (source_offset, display_offset) in [0, 1, 2, 5, 6, 7, 8, 11].into_iter().enumerate() {
            assert_eq!(
                first.display_range(source_offset..source_offset),
                display_offset..display_offset
            );
        }
        let adjacent_tabs = source_lines("\t\té\t");
        assert_eq!(adjacent_tabs[0].display.as_str(), "        é   ");
        assert_eq!(adjacent_tabs[0].display_tabs.len(), 3);
        for (source_offset, display_offset) in [0, 4, 8, 9, 10, 13].into_iter().enumerate() {
            assert_eq!(
                adjacent_tabs[0].display_range(source_offset..source_offset),
                display_offset..display_offset
            );
        }
        let long_line = source_lines("a long source line without tabs uses shared heap storage");
        assert_eq!(long_line[0].text.as_ptr(), long_line[0].display.as_ptr());
        let long_tab_line = source_lines(&format!("{}\t", "a".repeat(100_000)));
        assert_eq!(long_tab_line[0].display_tabs.len(), 1);
    }
}
