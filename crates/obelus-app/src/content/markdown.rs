use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::sync::Arc;

use markdown::mdast::Node;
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
    pub text: Arc<str>,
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
    let position = node
        .position()
        .expect("markdown parsed from source positions every node");
    source[position.start.offset..position.end.offset].trim_end()
}

fn rendered_with_its_definitions(node: &Node, verbatim: &str, definitions: &Definitions) -> String {
    let mut references = Vec::new();
    collect_references(node, &mut references);
    let in_scope: Vec<&str> = references
        .into_iter()
        .filter_map(|identifier| definitions.get(identifier).copied())
        .collect();
    if in_scope.is_empty() {
        return verbatim.to_owned();
    }
    format!("{verbatim}\n\n{}", in_scope.join("\n"))
}

fn plain_text(node: &Node) -> String {
    if let Node::FootnoteReference(reference) = node {
        return format!(
            "[^{}]",
            reference.label.as_deref().unwrap_or(&reference.identifier)
        );
    }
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
        let first_line = node
            .position()
            .expect("markdown parsed from source positions every node")
            .start
            .line;
        Self {
            kind: BlockKind::of(node),
            lines: first_line..=first_line + verbatim.matches('\n').count(),
            source: Arc::from(verbatim),
            text: Arc::from(plain_text(node)),
            rendered: Arc::from(rendered_with_its_definitions(node, verbatim, definitions)),
        }
    }
}

impl BlockKind {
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
    fn a_block_carries_its_verbatim_source_and_its_plain_text() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);
        let paragraph = &doc.blocks()[1];

        assert_eq!(&*paragraph.source, "Ship the queue *before* the diff view.");
        assert_eq!(&*paragraph.text, "Ship the queue before the diff view.");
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
        assert_eq!(&*doc.blocks()[0].text, "Queues need care.[^q]");
        assert_eq!(
            blocks,
            [
                (BlockKind::Paragraph, 1..=1, "Queues need care.[^q]"),
                (
                    BlockKind::Footnote,
                    3..=4,
                    "[^q]: See [the spec][s].\n    Twice over.\n\n[s]: https://example.com/spec"
                ),
            ]
        );
    }

    #[test]
    fn an_unclosed_fence_does_not_swallow_link_definitions() {
        let doc = MarkdownDoc::parse("[s]: https://example.com\n\n```\nsee [x][s]");

        assert_eq!(&*doc.blocks()[0].rendered, "```\nsee [x][s]");
    }

    #[test]
    fn plain_text_separates_list_items_and_table_cells() {
        let doc = MarkdownDoc::parse("- one\n  - nested\n\n| A | B |\n| - | - |\n| 1 | 2 |\n");

        let texts: Vec<_> = doc.blocks().iter().map(|block| &*block.text).collect();
        assert_eq!(texts, ["one nested", "A B 1 2"]);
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
