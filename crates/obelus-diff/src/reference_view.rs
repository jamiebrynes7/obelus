use std::ops::Range;

use gpui_kit::SharedString;

use super::{
    DiffFile, DiffFileStatus,
    document::{FileSide, LinePair},
};

fn line_ranges(text: &str) -> Vec<Range<usize>> {
    let mut offset = 0;
    text.split_inclusive('\n')
        .map(|line| {
            let range = offset..offset + line.len();
            offset = range.end;
            range
        })
        .collect()
}

impl DiffFile {
    pub fn unchanged(path: impl Into<SharedString>, text: &str) -> Self {
        Self::excerpts(path, [(1, text)])
    }

    pub fn excerpts<'a>(
        path: impl Into<SharedString>,
        parts: impl IntoIterator<Item = (usize, &'a str)>,
    ) -> Self {
        let path = path.into();
        let mut source = String::new();
        let mut lines = Vec::new();
        for (first, text) in parts {
            if !source.is_empty() && !source.ends_with('\n') {
                source.push('\n');
            }
            debug_assert!(
                lines.last().is_none_or(|(line, _)| first.max(1) > *line),
                "excerpt parts must come in file order without overlap"
            );
            let offset = source.len();
            lines.extend(
                line_ranges(text)
                    .into_iter()
                    .enumerate()
                    .map(|(ix, range)| {
                        (first.max(1) + ix, offset + range.start..offset + range.end)
                    }),
            );
            source.push_str(text);
        }
        let pairs = (0..lines.len())
            .map(|ix| LinePair::new(None, Some(ix), false))
            .collect();
        DiffFile::new(
            DiffFileStatus::Unchanged,
            FileSide::new(Some(path.clone()), String::new(), []),
            FileSide::new(Some(path), source, lines),
            pairs,
            Vec::new(),
            Vec::new(),
            false,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DiffSide;

    #[test]
    fn unchanged_files_show_every_line_once() {
        let file = DiffFile::unchanged("src/lib.rs", "one\r\ntwo\nlast");
        assert_eq!(file.status(), DiffFileStatus::Unchanged);
        assert!(!file.has_changes());
        assert_eq!(file.lines_count(DiffSide::Modified), 3);
        assert_eq!(file.lines_count(DiffSide::Original), 0);
        assert_eq!(
            file.text_for_lines(DiffSide::Modified, 1, 3),
            "one\r\ntwo\nlast"
        );
        assert!(DiffFile::unchanged("empty", "").pairs().is_empty());
    }

    #[test]
    fn excerpts_keep_each_parts_line_numbers() {
        let file = DiffFile::excerpts(
            "src/lib.rs",
            [
                (40, "fn a() {\n}\n"),
                (90, "fn b() {}"),
                (120, "fn c() {}\n"),
            ],
        );
        assert_eq!(file.status(), DiffFileStatus::Unchanged);
        let numbers: Vec<usize> = (0..file.lines_count(DiffSide::Modified))
            .map(|ix| file.line_number(DiffSide::Modified, ix))
            .collect();
        assert_eq!(numbers, [40, 41, 90, 120]);
        assert_eq!(file.line_index(DiffSide::Modified, 90), Some(2));
        assert_eq!(file.line_index(DiffSide::Modified, 60), None);
        assert_eq!(
            file.text_for_lines(DiffSide::Modified, 90, 120),
            "fn b() {}\nfn c() {}\n"
        );
    }
}
