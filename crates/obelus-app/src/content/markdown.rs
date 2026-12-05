use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::sync::Arc;

use markdown::mdast::{FootnoteDefinition, Node};
use markdown::{ParseOptions, to_mdast};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownDoc {
    blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
    pub lines: RangeInclusive<usize>,
    pub source: Arc<str>,
    pub accessible_name: Arc<str>,
    pub rendered: Arc<str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    Heading { depth: u8 },
    Paragraph,
    ListItem,
    Code,
    Table,
    Quote,
    Footnote,
    Rule,
    Other,
}

type Definitions<'a> = HashMap<&'a str, &'a str>;

impl MarkdownDoc {
    pub fn parse(source: &str) -> Self {
        let root = to_mdast(source, &ParseOptions::gfm())
            .expect("markdown parses without error unless MDX is enabled");
        let mut definitions = Definitions::new();
        collect_definitions(&root, source, &mut definitions);
        let blocks = root
            .children()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .flat_map(block_nodes)
            .map(|node| Block::of(node, source, &definitions))
            .collect();
        Self { blocks }
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }
}

fn block_nodes(node: &Node) -> Vec<&Node> {
    match node {
        Node::List(list) => list.children.iter().collect(),
        Node::Definition(_) => Vec::new(),
        block => vec![block],
    }
}

fn collect_definitions<'a>(node: &'a Node, source: &'a str, into: &mut Definitions<'a>) {
    if let Node::Definition(definition) = node {
        into.entry(definition.identifier.as_str())
            .or_insert_with(|| verbatim(node, source));
    }
    for child in node.children().into_iter().flatten() {
        collect_definitions(child, source, into);
    }
}

fn collect_references<'a>(node: &'a Node, into: &mut Vec<&'a str>) {
    let identifier = match node {
        Node::LinkReference(reference) => Some(reference.identifier.as_str()),
        Node::ImageReference(reference) => Some(reference.identifier.as_str()),
        _ => None,
    };
    if let Some(identifier) = identifier.filter(|identifier| !into.contains(identifier)) {
        into.push(identifier);
    }
    for child in node.children().into_iter().flatten() {
        collect_references(child, into);
    }
}

fn verbatim<'a>(node: &Node, source: &'a str) -> &'a str {
    let position = position_of(node);
    source[position.start.offset..position.end.offset].trim_end()
}

const FOOTNOTE_CONTINUATION_INDENT: usize = 4;
const TAB_STOP: usize = 4;

fn rendered_body<'a>(node: &Node, verbatim: &'a str, source: &'a str) -> Cow<'a, str> {
    match node {
        Node::FootnoteDefinition(footnote) => {
            Cow::Owned(footnote_body_behind_marker(footnote, source))
        }
        _ => Cow::Borrowed(verbatim),
    }
}

fn written_label<'a>(label: Option<&'a str>, identifier: &'a str) -> &'a str {
    label.unwrap_or(identifier)
}

fn footnote_body_behind_marker(footnote: &FootnoteDefinition, source: &str) -> String {
    let marker = format!(
        "*\\[\\^{}\\]:*",
        escaped(written_label(
            footnote.label.as_deref(),
            &footnote.identifier
        ))
    );
    let (Some(first), Some(last)) = (footnote.children.first(), footnote.children.last()) else {
        return marker;
    };
    let body = source[position_of(first).start.offset..position_of(last).end.offset]
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .split('\n')
        .enumerate()
        .map(|(index, line)| match index {
            0 => Cow::Borrowed(line),
            _ => as_written_outside_the_footnote(line),
        })
        .collect::<Vec<_>>()
        .join("\n");
    match first {
        Node::Paragraph(_) => format!("{marker} {body}"),
        _ => format!("{marker}\n\n{body}"),
    }
}

fn as_written_outside_the_footnote(line: &str) -> Cow<'_, str> {
    let mut column = 0;
    let mut consumed = 0;
    for character in line.chars() {
        if column >= FOOTNOTE_CONTINUATION_INDENT {
            break;
        }
        column = match character {
            ' ' => column + 1,
            '\t' => (column / TAB_STOP + 1) * TAB_STOP,
            _ => break,
        };
        consumed += character.len_utf8();
    }
    let rest = &line[consumed..];
    if column < FOOTNOTE_CONTINUATION_INDENT && !rest.trim().is_empty() {
        return lazy_continuation(rest);
    }
    match column.saturating_sub(FOOTNOTE_CONTINUATION_INDENT) {
        0 => Cow::Borrowed(rest),
        overshoot => Cow::Owned(format!("{}{rest}", " ".repeat(overshoot))),
    }
}

fn lazy_continuation(line: &str) -> Cow<'_, str> {
    match line.chars().next() {
        Some(first) if first.is_ascii_punctuation() && first != '\\' => {
            Cow::Owned(format!("\\{line}"))
        }
        _ => Cow::Borrowed(line),
    }
}

fn position_of(node: &Node) -> &markdown::unist::Position {
    node.position()
        .expect("markdown parsed from source positions every node")
}

fn escaped(text: &str) -> String {
    text.chars()
        .flat_map(|character| {
            let escape = character.is_ascii_punctuation().then_some('\\');
            escape.into_iter().chain(std::iter::once(character))
        })
        .collect()
}

fn rendered_with_its_definitions(node: &Node, body: &str, definitions: &Definitions) -> String {
    let mut references = Vec::new();
    collect_references(node, &mut references);
    let in_scope: Vec<&str> = references
        .into_iter()
        .filter_map(|identifier| definitions.get(identifier).copied())
        .collect();
    if in_scope.is_empty() {
        return body.to_owned();
    }
    format!("{body}\n\n{}", in_scope.join("\n"))
}

fn plain_text(node: &Node) -> String {
    match node {
        Node::FootnoteReference(reference) => format!(
            "[^{}]",
            written_label(reference.label.as_deref(), &reference.identifier)
        ),
        Node::FootnoteDefinition(footnote) => {
            let marker = format!(
                "[^{}]:",
                written_label(footnote.label.as_deref(), &footnote.identifier)
            );
            match joined_plain_text_of_children(node) {
                body if body.is_empty() => marker,
                body => format!("{marker} {body}"),
            }
        }
        _ => joined_plain_text_of_children(node),
    }
}

fn joined_plain_text_of_children(node: &Node) -> String {
    let Some(children) = node.children() else {
        return node.to_string();
    };
    let separator = match node {
        Node::List(_)
        | Node::ListItem(_)
        | Node::Blockquote(_)
        | Node::Table(_)
        | Node::TableRow(_)
        | Node::FootnoteDefinition(_) => " ",
        _ => "",
    };
    children
        .iter()
        .map(plain_text)
        .collect::<Vec<_>>()
        .join(separator)
}

impl Block {
    fn of(node: &Node, source: &str, definitions: &Definitions) -> Self {
        let verbatim = verbatim(node, source);
        let first_line = position_of(node).start.line;
        Self {
            kind: BlockKind::of(node),
            lines: first_line..=first_line + verbatim.matches('\n').count(),
            source: Arc::from(verbatim),
            accessible_name: Arc::from(plain_text(node)),
            rendered: Arc::from(rendered_with_its_definitions(
                node,
                &rendered_body(node, verbatim, source),
                definitions,
            )),
        }
    }
}

impl BlockKind {
    pub fn takes_comments(self) -> bool {
        self != Self::Rule
    }

    fn of(node: &Node) -> Self {
        match node {
            Node::Heading(heading) => Self::Heading {
                depth: heading.depth,
            },
            Node::Paragraph(_) => Self::Paragraph,
            Node::ListItem(_) => Self::ListItem,
            Node::Code(_) => Self::Code,
            Node::Table(_) => Self::Table,
            Node::Blockquote(_) => Self::Quote,
            Node::FootnoteDefinition(_) => Self::Footnote,
            Node::ThematicBreak(_) => Self::Rule,
            _ => Self::Other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_BLOCK: &str = include_str!("../../tests/fixtures/every-block.md");

    fn outline(doc: &MarkdownDoc) -> Vec<(BlockKind, RangeInclusive<usize>)> {
        doc.blocks()
            .iter()
            .map(|block| (block.kind, block.lines.clone()))
            .collect()
    }

    #[test]
    fn each_top_level_block_keeps_its_kind_and_source_lines() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);

        assert_eq!(
            outline(&doc),
            [
                (BlockKind::Heading { depth: 1 }, 1..=1),
                (BlockKind::Paragraph, 3..=3),
                (BlockKind::ListItem, 5..=5),
                (BlockKind::ListItem, 6..=6),
                (BlockKind::Code, 8..=10),
                (BlockKind::Table, 12..=14),
                (BlockKind::Quote, 16..=16),
            ]
        );
    }

    #[test]
    fn a_block_carries_its_verbatim_source_and_its_accessible_name() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);
        let paragraph = &doc.blocks()[1];

        assert_eq!(&*paragraph.source, "Ship the queue *before* the diff view.");
        assert_eq!(
            &*paragraph.accessible_name,
            "Ship the queue before the diff view."
        );
    }

    #[test]
    fn a_code_block_source_includes_its_fences() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);

        assert_eq!(&*doc.blocks()[4].source, "```rust\nfn main() {}\n```");
    }

    #[test]
    fn source_is_sliced_by_byte_so_multibyte_text_survives() {
        let doc = MarkdownDoc::parse("# Café ☕\n\nNaïve — façade\n");

        let sources: Vec<_> = doc.blocks().iter().map(|block| &*block.source).collect();
        assert_eq!(sources, ["# Café ☕", "Naïve — façade"]);
    }

    #[test]
    fn a_thematic_break_is_a_rule_and_raw_html_is_other() {
        let doc = MarkdownDoc::parse("---\n\n<div>hi</div>\n");

        assert_eq!(
            outline(&doc),
            [(BlockKind::Rule, 1..=1), (BlockKind::Other, 3..=3)]
        );
    }

    #[test]
    fn each_list_item_is_its_own_block_and_keeps_its_nested_content() {
        let doc = MarkdownDoc::parse("1. first\n2. second\n   - nested\n\n   more\n\nAfter.\n");

        let items: Vec<_> = doc
            .blocks()
            .iter()
            .map(|block| (block.kind, block.lines.clone(), &*block.source))
            .collect();
        assert_eq!(
            items,
            [
                (BlockKind::ListItem, 1..=1, "1. first"),
                (
                    BlockKind::ListItem,
                    2..=5,
                    "2. second\n   - nested\n\n   more"
                ),
                (BlockKind::Paragraph, 7..=7, "After."),
            ]
        );
    }

    #[test]
    fn link_definitions_are_not_blocks_and_a_block_renders_with_those_it_references() {
        let doc = MarkdownDoc::parse(
            "See [the spec][S] and ![logo][l].\n\n# After\n\n> [s]: https://example.com/spec\n\n[l]: logo.png\n[unused]: nowhere\n",
        );

        let blocks = doc.blocks();
        assert_eq!(blocks.len(), 3);
        assert_eq!(
            &*blocks[0].rendered,
            "See [the spec][S] and ![logo][l].\n\n[s]: https://example.com/spec\n[l]: logo.png"
        );
        assert_eq!(&*blocks[1].rendered, "# After");
    }

    #[test]
    fn a_footnote_definition_is_its_own_block_and_its_reference_renders_as_written() {
        let doc = MarkdownDoc::parse(
            "Queues need care.[^q]\n\n[^q]: See [the spec][s].\n    Twice over.\n\n[s]: https://example.com/spec\n",
        );

        let blocks: Vec<_> = doc
            .blocks()
            .iter()
            .map(|block| (block.kind, block.lines.clone(), &*block.rendered))
            .collect();
        assert_eq!(&*doc.blocks()[0].accessible_name, "Queues need care.[^q]");
        assert_eq!(
            blocks,
            [
                (BlockKind::Paragraph, 1..=1, "Queues need care.[^q]"),
                (
                    BlockKind::Footnote,
                    3..=4,
                    "*\\[\\^q\\]:* See [the spec][s].\nTwice over.\n\n[s]: https://example.com/spec"
                ),
            ]
        );
    }

    #[test]
    fn a_footnote_renders_its_paragraphs_lists_and_code_behind_its_marker() {
        let doc = MarkdownDoc::parse(
            "Ship it.[^why]\n\n[^why]: First.\n\n    Second:\n\n    - one\n    - two\n\n    ```rust\n      fn main() {}\n    ```\n",
        );

        assert_eq!(
            &*doc.blocks()[1].rendered,
            "*\\[\\^why\\]:* First.\n\nSecond:\n\n- one\n- two\n\n```rust\n  fn main() {}\n```"
        );
    }

    fn outline_of_nodes(nodes: &[Node]) -> Vec<(std::mem::Discriminant<Node>, String)> {
        nodes
            .iter()
            .map(|node| (std::mem::discriminant(node), node.to_string()))
            .collect()
    }

    fn reparsed_without_marker(rendered: &str, marker: &str) -> Vec<Node> {
        let mut children = to_mdast(rendered, &ParseOptions::gfm())
            .expect("markdown parses without error unless MDX is enabled")
            .children()
            .cloned()
            .unwrap_or_default();
        if children
            .first()
            .is_some_and(|first| first.to_string() == marker)
        {
            children.remove(0);
            return children;
        }
        if let Some(Node::Paragraph(paragraph)) = children.first_mut()
            && let Some(Node::Emphasis(_)) = paragraph.children.first()
        {
            paragraph.children.remove(0);
            if let Some(Node::Text(text)) = paragraph.children.first_mut() {
                text.value = text.value.trim_start().to_owned();
            }
        }
        children
    }

    #[test]
    fn a_footnote_body_reparses_outside_the_footnote_into_the_same_blocks() {
        let cases = [
            "[^a]: para\n===\n",
            "[^a]: para\n| a | b |\n| - | - |\n",
            "[^a]: para\n\\*lazy\n",
            "[^a]: first\n\n  \tsecond\n",
            "[^a]: first\n\n\t  second\n",
            "[^a]: first\n\n\t\tcode\n",
            "[^a]: first\r\n\r\n    second\r\n",
            "[^a]: first\r\r    second\r\r        code\r",
            "[^a]: first\n\n    ```\n      indented\n    ```\n",
            "[^a]: first\n\n    - one\n\n      more\n",
            "[^a]: first\n    ===\n",
        ];

        for case in cases {
            let root = to_mdast(case, &ParseOptions::gfm())
                .expect("markdown parses without error unless MDX is enabled");
            let Some(Node::FootnoteDefinition(footnote)) = root.children().and_then(|c| c.first())
            else {
                panic!("{case:?} parses as a footnote definition");
            };
            let doc = MarkdownDoc::parse(case);

            assert_eq!(
                outline_of_nodes(&reparsed_without_marker(&doc.blocks()[0].rendered, "[^a]:")),
                outline_of_nodes(&footnote.children),
                "{case:?} rendered as {:?}",
                doc.blocks()[0].rendered
            );
        }
    }

    #[test]
    fn a_footnote_opening_with_a_non_paragraph_puts_its_marker_on_its_own_line() {
        let doc = MarkdownDoc::parse("[^a_b]: - item\n");

        assert_eq!(&*doc.blocks()[0].rendered, "*\\[\\^a\\_b\\]:*\n\n- item");
    }

    #[test]
    fn a_footnote_accessible_name_opens_with_the_marker_it_draws() {
        let doc = MarkdownDoc::parse(
            "[^Q]: See [the spec](https://example.com).\n\n    Twice over.\n\n[^l]: - one\n    - two\n\n[^e]:\n",
        );

        let names: Vec<_> = doc
            .blocks()
            .iter()
            .map(|block| &*block.accessible_name)
            .collect();
        assert_eq!(
            names,
            ["[^Q]: See the spec. Twice over.", "[^l]: one two", "[^e]:"]
        );
    }

    #[test]
    fn an_empty_footnote_renders_its_marker_alone() {
        let doc = MarkdownDoc::parse("[^q]:\n");

        assert_eq!(&*doc.blocks()[0].rendered, "*\\[\\^q\\]:*");
    }

    #[test]
    fn an_unclosed_fence_does_not_swallow_link_definitions() {
        let doc = MarkdownDoc::parse("[s]: https://example.com\n\n```\nsee [x][s]");

        assert_eq!(&*doc.blocks()[0].rendered, "```\nsee [x][s]");
    }

    #[test]
    fn an_accessible_name_separates_list_items_and_table_cells() {
        let doc = MarkdownDoc::parse("- one\n  - nested\n\n| A | B |\n| - | - |\n| 1 | 2 |\n");

        let names: Vec<_> = doc
            .blocks()
            .iter()
            .map(|block| &*block.accessible_name)
            .collect();
        assert_eq!(names, ["one nested", "A B 1 2"]);
    }

    #[test]
    fn without_link_definitions_a_block_renders_its_own_source() {
        let doc = MarkdownDoc::parse("# Alone\n");

        assert_eq!(&*doc.blocks()[0].rendered, "# Alone");
    }

    #[test]
    fn a_block_at_the_end_of_a_doc_without_a_final_newline_keeps_its_last_line() {
        let doc = MarkdownDoc::parse("# A\n\nline one\nline two");

        assert_eq!(doc.blocks()[1].lines, 3..=4);
    }

    #[test]
    fn an_empty_document_has_no_blocks() {
        assert_eq!(MarkdownDoc::parse("").blocks(), []);
        assert_eq!(MarkdownDoc::parse("\n\n  \n").blocks(), []);
    }
}
