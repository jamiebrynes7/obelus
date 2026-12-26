use std::ops::RangeInclusive;
use std::sync::Arc;

use markdown::mdast::Node;
use saphyr::{LoadableYamlNode, MarkedYaml, Scalar, YamlData};

use crate::content::doc_image::ImagesRef;
use crate::content::markdown::{dedented, escaped, lines_of, position_of};
use crate::content::markdown_table::Cell;

const NON_BREAKING_SPACE: &str = "\u{a0}";
const NON_BREAKING_TAB: &str = "\u{a0}\u{a0}\u{a0}\u{a0}";

pub(super) struct FrontMatter {
    pub(super) rows: Vec<Vec<Cell>>,
}

impl FrontMatter {
    pub(super) fn of(node: &Node) -> Option<Self> {
        let Node::Yaml(yaml) = node else {
            return None;
        };
        let documents = MarkedYaml::load_from_str(&yaml.value).ok()?;
        let [document] = documents.as_slice() else {
            return None;
        };
        let YamlData::Mapping(mapping) = &document.data else {
            return None;
        };
        let written = Written::of(&yaml.value, position_of(node).start.line);
        let rows = mapping
            .iter()
            .map(|(key, value)| {
                let key_cell = written.cell(key, written.shown_scalar(key)?)?;
                let value_cell = match &value.data {
                    YamlData::Value(Scalar::Null) => None,
                    _ => Some(written.cell(value, written.shown_value(value)?)?),
                };
                Some(std::iter::once(key_cell).chain(value_cell).collect())
            })
            .collect::<Option<Vec<_>>>()?;
        if rows.is_empty() {
            return None;
        }
        Some(Self { rows })
    }
}

struct Written<'a> {
    yaml: &'a str,
    byte_offset_of_char: Vec<usize>,
    lines_before: usize,
}

struct Spot<'a> {
    text: &'a str,
    line: usize,
    column: usize,
}

impl<'a> Written<'a> {
    fn of(yaml: &'a str, lines_before: usize) -> Self {
        Self {
            yaml,
            byte_offset_of_char: yaml
                .char_indices()
                .map(|(offset, _)| offset)
                .chain(std::iter::once(yaml.len()))
                .collect(),
            lines_before,
        }
    }

    fn spot_of(&self, node: &MarkedYaml) -> Option<Spot<'a>> {
        let start = *self.byte_offset_of_char.get(node.span.start.index())?;
        let end = *self.byte_offset_of_char.get(node.span.end.index())?;
        let (start, column) = self.back_to_its_dash(node, start)?;
        let text = self.yaml.get(start..)?;
        let spanned = text.get(..end.checked_sub(start)?)?;
        let after = text.get(spanned.len()..)?;
        let with_closing_bracket = match (spanned.chars().next(), after.chars().next()) {
            (Some('['), Some(']')) | (Some('{'), Some('}')) => text.get(..spanned.len() + 1)?,
            _ => spanned,
        };
        Some(Spot {
            text: with_closing_bracket.trim_end(),
            line: self.lines_before + node.span.start.line(),
            column,
        })
    }

    fn back_to_its_dash(&self, node: &MarkedYaml, start: usize) -> Option<(usize, usize)> {
        let column = node.span.start.col();
        let starts_with_its_dash = self.yaml.get(start..)?.starts_with(['-', '[']);
        if !matches!(node.data, YamlData::Sequence(_)) || starts_with_its_dash {
            return Some((start, column));
        }
        let Some(dash) = self
            .yaml
            .get(..start)?
            .trim_end_matches([' ', '\t'])
            .strip_suffix('-')
        else {
            return Some((start, column));
        };
        let dash_start = dash.len();
        let moved_back = self.yaml.get(dash_start..start)?.chars().count();
        Some((dash_start, column.checked_sub(moved_back)?))
    }

    fn shown_scalar(&self, node: &MarkedYaml) -> Option<String> {
        match &node.data {
            YamlData::Value(Scalar::String(text)) if !text.is_empty() => {
                Some(with_its_line_breaks(text))
            }
            YamlData::Value(_) => self.spot_of(node).map(|spot| escaped(spot.text)),
            _ => None,
        }
    }

    fn shown_value(&self, value: &MarkedYaml) -> Option<String> {
        match &value.data {
            YamlData::Value(_) => self.shown_scalar(value),
            YamlData::Sequence(items) if items.is_empty() => {
                self.spot_of(value).map(|spot| escaped(spot.text))
            }
            YamlData::Mapping(entries) if entries.is_empty() => {
                self.spot_of(value).map(|spot| escaped(spot.text))
            }
            YamlData::Sequence(items) if items.iter().all(is_scalar) => Some(
                items
                    .iter()
                    .map(|item| self.shown_scalar(item).map(|item| format!("- {item}")))
                    .collect::<Option<Vec<_>>>()?
                    .join("\n"),
            ),
            _ => {
                let spot = self.spot_of(value)?;
                Some(fenced_yaml(&dedented(spot.text, spot.column)))
            }
        }
    }

    fn name_of(&self, node: &MarkedYaml) -> Option<String> {
        match &node.data {
            YamlData::Value(Scalar::String(text)) if !text.is_empty() => {
                Some(text.trim().to_owned())
            }
            YamlData::Sequence(items) if !items.is_empty() && items.iter().all(is_scalar) => Some(
                items
                    .iter()
                    .map(|item| self.name_of(item))
                    .collect::<Option<Vec<_>>>()?
                    .join(", "),
            ),
            _ => self.spot_of(node).map(|spot| spot.text.trim().to_owned()),
        }
    }

    fn cell(&self, node: &MarkedYaml, rendered: String) -> Option<Cell> {
        let spot = self.spot_of(node)?;
        let (lines, columns) = spanned(spot.line, spot.column + 1, spot.text);
        Some(Cell {
            lines,
            columns,
            source: Arc::from(spot.text),
            accessible_name: Arc::from(self.name_of(node)?),
            rendered: Arc::from(rendered),
            images: ImagesRef::None,
        })
    }
}

fn spanned(
    first_line: usize,
    first_column: usize,
    text: &str,
) -> (RangeInclusive<usize>, RangeInclusive<usize>) {
    let written_lines: Vec<&str> = lines_of(text).collect();
    let last_line = first_line + written_lines.len().saturating_sub(1);
    let last_line_length = written_lines.last().map_or(0, |line| line.chars().count());
    let last_column = match written_lines.len() {
        0 | 1 => first_column + last_line_length.saturating_sub(1),
        _ => last_line_length.max(1),
    };
    (first_line..=last_line, first_column..=last_column)
}

fn with_its_line_breaks(text: &str) -> String {
    lines_of(text.trim_end_matches(['\n', '\r']))
        .map(with_its_indentation)
        .collect::<Vec<_>>()
        .join("\\\n")
}

fn with_its_indentation(line: &str) -> String {
    let text = line.trim_start_matches([' ', '\t']);
    let indentation: String = line[..line.len() - text.len()]
        .chars()
        .map(|space| match space {
            '\t' => NON_BREAKING_TAB,
            _ => NON_BREAKING_SPACE,
        })
        .collect();
    format!("{indentation}{}", escaped(text))
}

fn is_scalar(node: &MarkedYaml) -> bool {
    matches!(node.data, YamlData::Value(_))
}

pub(super) fn fenced_yaml(yaml: &str) -> String {
    let longest_backtick_run = yaml
        .split(|character| character != '`')
        .map(str::len)
        .max()
        .unwrap_or(0);
    let fence = "`".repeat(longest_backtick_run.max(2) + 1);
    format!("{fence}yaml\n{yaml}\n{fence}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::markdown_table::{Table, TableHead};
    use crate::content::{Block, BlockKind, MarkdownDoc, RowPlace};

    fn front_matter_block(source: &str) -> Block {
        MarkdownDoc::parse(source).blocks()[0].clone()
    }

    fn front_matter_of(source: &str) -> Table {
        front_matter_block(source)
            .table
            .expect("front matter that is a mapping is a table")
    }

    type WrittenCell<'a> = (RangeInclusive<usize>, RangeInclusive<usize>, &'a str);

    fn written_rows(table: &Table) -> Vec<Vec<WrittenCell<'_>>> {
        table
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| (cell.lines.clone(), cell.columns.clone(), &*cell.source))
                    .collect()
            })
            .collect()
    }

    fn rendered_rows(table: &Table) -> Vec<Vec<&str>> {
        table
            .rows
            .iter()
            .map(|row| row.iter().map(|cell| &*cell.rendered).collect())
            .collect()
    }

    #[test]
    fn a_front_matter_mapping_is_a_two_column_table_of_where_each_key_and_value_is_written() {
        let block = front_matter_block(
            "---\nDate: 2026-12-18\nSupersedes:  §Store (session files)\n---\n\n# Title\n",
        );

        assert_eq!(block.kind, BlockKind::FrontMatter);
        assert_eq!(block.lines, 1..=4);
        let table = block.table.expect("a mapping is a table");
        assert_eq!(table.head, TableHead::FirstColumn);
        assert_eq!(
            written_rows(&table),
            [
                vec![(2..=2, 1..=4, "Date"), (2..=2, 7..=16, "2026-12-18")],
                vec![
                    (3..=3, 1..=10, "Supersedes"),
                    (3..=3, 14..=35, "§Store (session files)")
                ],
            ]
        );
    }

    #[test]
    fn front_matter_rows_are_all_body_rows_each_named_by_its_key() {
        let table = front_matter_of("---\nDate: 2026-12-18\n---\n");

        assert_eq!(table.row_place(0), RowPlace::Body { number: 1 });
        assert_eq!(table.row_name(0), Some("Date"));
        assert_eq!(table.column_name(1), None);
        assert!(table.heads_its_row(0));
        assert!(!table.heads_its_row(1));
    }

    #[test]
    fn a_value_shows_as_yaml_reads_it_in_plain_text() {
        let table = front_matter_of(
            "---\ntitle: \"quo: ted\"\nemphasis: not *markdown*\nversion: 1.50\ndraft: true\n---\n",
        );

        assert_eq!(
            rendered_rows(&table),
            [
                vec!["title", "quo\\: ted"],
                vec!["emphasis", "not \\*markdown\\*"],
                vec!["version", "1\\.50"],
                vec!["draft", "true"],
            ]
        );
        assert_eq!(&*table.rows[0][1].source, "\"quo: ted\"");
        assert_eq!(&*table.rows[0][1].accessible_name, "quo: ted");
    }

    #[test]
    fn a_multi_line_string_keeps_its_line_breaks() {
        let table = front_matter_of("---\nsummary: |\n  line one\n  line two\n---\n");

        assert_eq!(
            rendered_rows(&table),
            [vec!["summary", "line one\\\nline two"]]
        );
        assert_eq!(written_rows(&table)[0][1].0, 2..=4);
    }

    #[test]
    fn a_list_of_plain_values_shows_one_item_per_line_and_spans_its_written_lines() {
        let table = front_matter_of("---\nauthors:\n  - Ada\n  - Grace\nflow: [a, b]\n---\n");

        assert_eq!(
            rendered_rows(&table),
            [vec!["authors", "- Ada\n- Grace"], vec!["flow", "- a\n- b"]]
        );
        assert_eq!(
            written_rows(&table),
            [
                vec![
                    (2..=2, 1..=7, "authors"),
                    (3..=4, 3..=9, "- Ada\n  - Grace")
                ],
                vec![(5..=5, 1..=4, "flow"), (5..=5, 7..=12, "[a, b]")],
            ]
        );
    }

    #[test]
    fn a_nested_value_shows_as_its_written_yaml() {
        let table = front_matter_of("---\nowner:\n  name: Ada\n  teams: [a, b]\n---\n");

        assert_eq!(
            rendered_rows(&table),
            [vec!["owner", "```yaml\nname: Ada\nteams: [a, b]\n```"]]
        );
        assert_eq!(written_rows(&table)[0][1].0, 3..=4);
    }

    #[test]
    fn a_list_written_at_its_key_indentation_spans_from_its_first_dash() {
        let table = front_matter_of("---\nauthors:\n- Ada\n- Grace\n---\n");

        assert_eq!(written_rows(&table)[0][1], (3..=4, 1..=7, "- Ada\n- Grace"));
        assert_eq!(rendered_rows(&table)[0][1], "- Ada\n- Grace");
    }

    #[test]
    fn a_list_of_mappings_at_its_key_indentation_shows_as_written() {
        let table = front_matter_of("---\npeople:\n- name: Ada\n  role: x\n- name: Grace\n---\n");

        assert_eq!(
            rendered_rows(&table)[0][1],
            "```yaml\n- name: Ada\n  role: x\n- name: Grace\n```"
        );
        assert_eq!(written_rows(&table)[0][1].0, 3..=5);
    }

    #[test]
    fn a_flow_list_spans_to_its_closing_bracket_past_spaces_and_comments() {
        let table = front_matter_of("---\na: [x, y ]\nb: [x # c\n  ]\n---\n");

        assert_eq!(written_rows(&table)[0][1], (2..=2, 4..=10, "[x, y ]"));
        assert_eq!(written_rows(&table)[1][1].0, 3..=4);
        assert!(written_rows(&table)[1][1].2.ends_with(']'));
    }

    #[test]
    fn columns_count_characters_not_bytes_across_lines() {
        let table = front_matter_of("---\nnamé: ünï\nlist:\n  - é\n  - ü\n---\n");

        assert_eq!(
            written_rows(&table),
            [
                vec![(2..=2, 1..=4, "namé"), (2..=2, 7..=9, "ünï")],
                vec![(3..=3, 1..=4, "list"), (4..=5, 3..=5, "- é\n  - ü")],
            ]
        );
    }

    #[test]
    fn blank_lines_and_tabs_keep_where_each_value_is_written() {
        let table = front_matter_of("---\n\n\na:\t1\n---\n");

        assert_eq!(
            written_rows(&table),
            [vec![(4..=4, 1..=1, "a"), (4..=4, 4..=4, "1")]]
        );
    }

    #[test]
    fn a_more_indented_line_keeps_its_indentation_without_becoming_markdown_code() {
        let table = front_matter_of("---\na: |2\n      code\n  text\n---\n");

        assert_eq!(
            rendered_rows(&table)[0][1],
            "\u{a0}\u{a0}\u{a0}\u{a0}code\\\ntext"
        );
    }

    #[test]
    fn an_empty_list_or_string_shows_as_written() {
        let table = front_matter_of("---\na: []\nb: ''\nc: {}\n---\n");

        assert_eq!(
            rendered_rows(&table),
            [
                vec!["a", "\\[\\]"],
                vec!["b", "\\'\\'"],
                vec!["c", "\\{\\}"]
            ]
        );
    }

    #[test]
    fn each_cell_is_named_by_its_plain_text() {
        let table = front_matter_of("---\na: |\n  one\n\n  two\nb:\n  - x\n  - y\n---\n");

        let names: Vec<Vec<&str>> = table
            .rows
            .iter()
            .map(|row| row.iter().map(|cell| &*cell.accessible_name).collect())
            .collect();
        assert_eq!(names, [vec!["a", "one\n\ntwo"], vec!["b", "x, y"]]);
    }

    #[test]
    fn node_properties_are_part_of_what_a_cell_spans() {
        let table = front_matter_of("---\n&k key: !!str 1\n---\n");

        assert_eq!(
            written_rows(&table),
            [vec![(2..=2, 1..=6, "&k key"), (2..=2, 9..=15, "!!str 1")]]
        );
        assert_eq!(rendered_rows(&table), [vec!["key", "1"]]);
    }

    #[test]
    fn an_empty_key_is_a_blank_key_cell() {
        let table = front_matter_of("---\n: v\n---\n");

        assert_eq!(
            written_rows(&table),
            [vec![(2..=2, 1..=1, ""), (2..=2, 3..=3, "v")]]
        );
        assert_eq!(table.row_name(0), None);
    }

    #[test]
    fn a_key_without_a_value_has_no_value_cell() {
        let table = front_matter_of("---\nempty:\nnext: x\n---\n");

        assert_eq!(rendered_rows(&table), [vec!["empty"], vec!["next", "x"]]);
    }

    #[test]
    fn front_matter_lines_after_crlf_keep_their_line_numbers() {
        let table = front_matter_of("---\r\na: 1\r\n\r\nb: 2\r\n---\r\n");

        assert_eq!(
            written_rows(&table),
            [
                vec![(2..=2, 1..=1, "a"), (2..=2, 4..=4, "1")],
                vec![(4..=4, 1..=1, "b"), (4..=4, 4..=4, "2")],
            ]
        );
    }

    #[test]
    fn front_matter_that_is_not_a_mapping_is_a_yaml_code_block() {
        for source in [
            "---\n- Ada\n- Grace\n---\n",
            "---\njust a string\n---\n",
            "---\nkey: [unclosed\n---\n",
            "---\n---\n",
        ] {
            let block = front_matter_block(source);

            assert_eq!(block.kind, BlockKind::FrontMatter, "{source:?}");
            assert_eq!(block.table, None, "{source:?}");
            assert!(block.rendered.starts_with("```yaml\n"), "{source:?}");
        }
    }

    #[test]
    fn a_yaml_code_block_fence_outlasts_any_backticks_in_the_yaml() {
        assert_eq!(fenced_yaml("a: ````"), "`````yaml\na: ````\n`````");
        assert_eq!(fenced_yaml("a: b"), "```yaml\na: b\n```");
    }

    #[test]
    fn front_matter_is_never_a_heading() {
        let doc = MarkdownDoc::parse("---\nDate: 2026-12-18\nStatus: draft\n---\n\n# Title\n");

        let headings: Vec<_> = doc
            .blocks()
            .iter()
            .filter(|block| matches!(block.kind, BlockKind::Heading { .. }))
            .map(|block| &*block.source)
            .collect();
        assert_eq!(headings, ["# Title"]);
    }
}
