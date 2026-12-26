use std::ops::RangeInclusive;
use std::sync::Arc;

use markdown::mdast::{AlignKind, Node};

use crate::content::doc_image::ImagesRef;
use crate::content::front_matter::FrontMatter;
use crate::content::markdown::{
    Definitions, parsed, plain_text, position_of, rendered_for_display,
};

const HEADING_ROW: usize = 0;
const HEADING_COLUMN: usize = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    pub rows: Vec<Vec<Cell>>,
    pub alignments: Vec<CellAlignment>,
    pub head: TableHead,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableHead {
    FirstRow,
    FirstColumn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowPlace {
    Header,
    Body { number: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellAlignment {
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub lines: RangeInclusive<usize>,
    pub columns: RangeInclusive<usize>,
    pub source: Arc<str>,
    pub accessible_name: Arc<str>,
    pub rendered: Arc<str>,
    pub images: ImagesRef,
}

impl From<FrontMatter> for Table {
    fn from(front_matter: FrontMatter) -> Self {
        Self {
            rows: front_matter.rows,
            alignments: vec![CellAlignment::Start; 2],
            head: TableHead::FirstColumn,
        }
    }
}

impl Table {
    pub(super) fn of(node: &Node, source: &str, definitions: &Definitions) -> Option<Self> {
        let Node::Table(table) = node else {
            return None;
        };
        Some(Self {
            rows: table
                .children
                .iter()
                .map(|row| {
                    row.children()
                        .map(Vec::as_slice)
                        .unwrap_or_default()
                        .iter()
                        .map(|cell| Cell::of(cell, source, definitions))
                        .collect()
                })
                .collect(),
            alignments: table.align.iter().copied().map(CellAlignment::of).collect(),
            head: TableHead::FirstRow,
        })
    }

    pub fn width(&self) -> usize {
        self.alignments.len()
    }

    pub fn cell(&self, row: usize, position: usize) -> Option<&Cell> {
        self.rows.get(row)?.get(position)
    }

    pub fn row_place(&self, row: usize) -> RowPlace {
        match (self.head, row.checked_sub(HEADING_ROW + 1)) {
            (TableHead::FirstRow, None) => RowPlace::Header,
            (TableHead::FirstRow, Some(below_header)) => RowPlace::Body {
                number: below_header + 1,
            },
            (TableHead::FirstColumn, _) => RowPlace::Body { number: row + 1 },
        }
    }

    pub fn heads_its_row(&self, position: usize) -> bool {
        self.head == TableHead::FirstColumn && position == HEADING_COLUMN
    }

    pub fn column_name(&self, position: usize) -> Option<&str> {
        match self.head {
            TableHead::FirstRow => non_blank(self.cell(HEADING_ROW, position)?),
            TableHead::FirstColumn => None,
        }
    }

    pub fn row_name(&self, row: usize) -> Option<&str> {
        match self.head {
            TableHead::FirstRow => None,
            TableHead::FirstColumn => non_blank(self.cell(row, HEADING_COLUMN)?),
        }
    }
}

fn non_blank(cell: &Cell) -> Option<&str> {
    let name = cell.accessible_name.trim();
    (!name.is_empty()).then_some(name)
}

impl CellAlignment {
    fn of(align: AlignKind) -> Self {
        match align {
            AlignKind::Center => Self::Center,
            AlignKind::Right => Self::End,
            AlignKind::Left | AlignKind::None => Self::Start,
        }
    }
}

impl Cell {
    fn of(cell: &Node, source: &str, definitions: &Definitions) -> Self {
        let children = cell.children().map(Vec::as_slice).unwrap_or_default();
        let (start, text, written) = match (children.first(), children.last()) {
            (Some(first), Some(last)) => {
                let start = &position_of(first).start;
                let text = &source[start.offset..position_of(last).end.offset];
                (start, text, text)
            }
            _ => {
                let position = position_of(cell);
                let span = &source[position.start.offset..position.end.offset];
                (&position.start, empty_cell_span(span), "")
            }
        };
        let first_column = column_at(source, start.offset);
        let images = ImagesRef::of(cell, source, &definitions.images, definitions.is_attached);
        Self {
            lines: start.line..=start.line,
            columns: first_column..=first_column + text.chars().count().saturating_sub(1),
            source: Arc::from(text),
            accessible_name: Arc::from(plain_text(cell)),
            rendered: Arc::from(rendered_for_display(
                children,
                &as_inline_text(written),
                definitions,
                &images,
            )),
            images,
        }
    }
}

fn empty_cell_span(span: &str) -> &str {
    span.strip_suffix('|')
        .filter(|opening| !opening.is_empty())
        .unwrap_or(span)
}

fn column_at(source: &str, offset: usize) -> usize {
    let line_start = source[..offset]
        .rfind(['\n', '\r'])
        .map_or(0, |line_ending| line_ending + 1);
    source[line_start..offset].chars().count() + 1
}

fn as_inline_text(text: &str) -> String {
    if parses_as_one_paragraph(text) {
        return text.to_owned();
    }
    let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    match text[digits..].chars().next() {
        Some('.' | ')') if digits > 0 => format!("{}\\{}", &text[..digits], &text[digits..]),
        Some(first) if digits == 0 && first.is_ascii_punctuation() => format!("\\{text}"),
        _ => text.to_owned(),
    }
}

fn parses_as_one_paragraph(text: &str) -> bool {
    let root = parsed(text);
    matches!(
        root.children().map(Vec::as_slice).unwrap_or_default(),
        [] | [Node::Paragraph(_)]
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::MarkdownDoc;

    fn table_of(source: &str) -> Table {
        MarkdownDoc::parse(source).blocks()[0]
            .table
            .clone()
            .expect("the first block is a table")
    }

    fn cell_outline(table: &Table) -> Vec<Vec<(usize, RangeInclusive<usize>, &str)>> {
        table
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| (*cell.lines.start(), cell.columns.clone(), &*cell.source))
                    .collect()
            })
            .collect()
    }

    #[test]
    fn a_table_keeps_each_cell_with_its_line_and_character_columns() {
        let table = table_of("| Stép | Owner |\n| ---- | ----- |\n| Cut  | A\\|da |\n");

        assert_eq!(
            cell_outline(&table),
            [
                vec![(1, 3..=6, "Stép"), (1, 10..=14, "Owner")],
                vec![(3, 3..=5, "Cut"), (3, 10..=14, "A\\|da")],
            ]
        );
    }

    #[test]
    fn a_cell_after_crlf_lines_counts_its_columns_from_its_own_line() {
        let table = table_of("| A | B |\r\n| - | - |\r\n| x | yz |\r\n");

        assert_eq!(cell_outline(&table)[1], [(3, 3..=3, "x"), (3, 7..=8, "yz")]);
    }

    #[test]
    fn an_empty_cell_spans_its_opening_pipe_and_the_spaces_after_it_and_renders_nothing() {
        let table = table_of("|  | A |  |\n| - | - | - |\n");

        assert_eq!(
            cell_outline(&table),
            [vec![(1, 1..=3, "|  "), (1, 6..=6, "A"), (1, 8..=10, "|  ")]]
        );
        assert_eq!(&*table.rows[0][0].rendered, "");
        assert_eq!(&*table.rows[0][2].rendered, "");
    }

    #[test]
    fn a_cell_renders_with_the_definitions_it_references() {
        let doc = MarkdownDoc::parse("| [spec][s] | B |\n| - | - |\n\n[s]: /spec\n");

        let cell = &doc.blocks()[0].table.as_ref().unwrap().rows[0][0];
        assert_eq!(&*cell.source, "[spec][s]");
        assert_eq!(&*cell.rendered, "[spec][s]\n\n[s]: /spec");
    }

    #[test]
    fn a_cell_carries_its_images_standalone_or_in_its_text() {
        let table =
            table_of("| ![queue](queue.png) | text ![icon](icon.png) | plain |\n| - | - | - |\n");

        let carried: Vec<Vec<&str>> = table.rows[0]
            .iter()
            .map(|cell| cell.images.all().iter().map(|image| &*image.name).collect())
            .collect();
        assert_eq!(carried, [vec!["queue.png"], vec!["icon.png"], vec![]]);
        assert!(matches!(table.rows[0][0].images, ImagesRef::Standalone(_)));
        assert!(matches!(table.rows[0][1].images, ImagesRef::InText(_)));
    }

    #[test]
    fn a_cell_that_would_open_a_block_on_its_own_renders_as_inline_text() {
        let table = table_of(
            "| - | 1. | *em* | # x | > q | *** | 12) | plain |\n| - | - | - | - | - | - | - | - |\n",
        );

        let rendered: Vec<_> = table.rows[0].iter().map(|cell| &*cell.rendered).collect();
        assert_eq!(
            rendered,
            [
                "\\-", "1\\.", "*em*", "\\# x", "\\> q", "\\***", "12\\)", "plain"
            ]
        );
        for text in rendered {
            assert!(parses_as_one_paragraph(text), "{text:?}");
        }
    }

    #[test]
    fn a_table_keeps_the_alignment_of_each_column_and_its_width() {
        let table = table_of("| a | b | c | d |\n| --- | :-: | --: | :-- |\n| only |\n");

        assert_eq!(
            table.alignments,
            [
                CellAlignment::Start,
                CellAlignment::Center,
                CellAlignment::End,
                CellAlignment::Start
            ]
        );
        assert_eq!(table.width(), 4);
        assert_eq!(table.rows[1].len(), 1);
        assert_eq!(table.cell(1, 1), None);
    }
}
