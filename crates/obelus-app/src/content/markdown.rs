use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::sync::Arc;

use markdown::mdast::{FootnoteDefinition, Node};
use markdown::{ParseOptions, to_mdast};
use obelus_protocol::{ImageDefinitions, parsed_document};

use crate::content::doc_image::{DocImage, ImagesRef, alt_of, with_images_as_alt_text};
use crate::content::doc_ref::{CellAt, DocRef, Referenced};
use crate::content::front_matter::{FrontMatter, fenced_yaml};
use crate::content::markdown_table::Table;
use crate::content::raw_html::text_of_raw_html;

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
    pub nesting: usize,
    pub table: Option<Table>,
    pub images: ImagesRef,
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
    FrontMatter,
    Other,
}

pub(super) struct Definitions<'a> {
    verbatim: HashMap<&'a str, &'a str>,
    pub(super) images: ImageDefinitions<'a>,
    pub(super) is_attached: &'a dyn Fn(&str) -> bool,
}

impl MarkdownDoc {
    #[cfg(test)]
    pub fn parse(source: &str) -> Self {
        Self::parse_with_attachments(source, &|_| true)
    }

    pub fn parse_with_attachments(source: &str, is_attached: &dyn Fn(&str) -> bool) -> Self {
        let root = parsed_document(source);
        let mut verbatim = HashMap::new();
        collect_definitions(&root, source, &mut verbatim);
        let definitions = Definitions {
            verbatim,
            images: ImageDefinitions::of(&root),
            is_attached,
        };
        let mut blocks = Vec::new();
        for node in root.children().map(Vec::as_slice).unwrap_or_default() {
            push_blocks(node, 0, source, &definitions, &mut blocks);
        }
        Self { blocks }
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    pub fn leaf_refs(&self) -> impl Iterator<Item = (DocRef, Referenced<'_>)> {
        self.blocks
            .iter()
            .enumerate()
            .flat_map(|(index, block)| block.leaf_refs(index))
    }

    pub fn resolve(&self, doc_ref: DocRef) -> Option<Referenced<'_>> {
        let block = self.blocks.get(doc_ref.block)?;
        let Some(CellAt { row, position }) = doc_ref.cell else {
            return Some(Referenced::Block(block));
        };
        block
            .table
            .as_ref()?
            .cell(row, position)
            .map(Referenced::Cell)
    }

    pub fn images_in_order(&self) -> impl Iterator<Item = (usize, &DocImage)> {
        self.leaf_refs().flat_map(|(doc_ref, referenced)| {
            referenced
                .images()
                .all()
                .iter()
                .map(move |image| (doc_ref.block, image))
        })
    }
}

impl Block {
    pub fn leaf_refs(&self, index: usize) -> impl Iterator<Item = (DocRef, Referenced<'_>)> {
        let whole_block = self
            .table
            .is_none()
            .then_some((DocRef::block(index), Referenced::Block(self)));
        let cells = self.table.iter().flat_map(move |table| {
            table.rows.iter().enumerate().flat_map(move |(row, cells)| {
                cells.iter().enumerate().map(move |(position, cell)| {
                    (DocRef::cell(index, row, position), Referenced::Cell(cell))
                })
            })
        });
        whole_block.into_iter().chain(cells)
    }
}

fn push_blocks(
    node: &Node,
    nesting: usize,
    source: &str,
    definitions: &Definitions,
    into: &mut Vec<Block>,
) {
    match node {
        Node::List(list) => {
            for item in &list.children {
                push_list_item_blocks(item, nesting, source, definitions, into);
            }
        }
        Node::Definition(_) => {}
        block => into.push(Block::of(block, nesting, source, definitions)),
    }
}

fn push_list_item_blocks(
    item: &Node,
    nesting: usize,
    source: &str,
    definitions: &Definitions,
    into: &mut Vec<Block>,
) {
    let children = item.children().map(Vec::as_slice).unwrap_or_default();
    let Some(first_nested_list) = children
        .iter()
        .position(|child| matches!(child, Node::List(_)))
    else {
        into.push(Block::of(item, nesting, source, definitions));
        return;
    };
    let (own_text, nested) = children.split_at(first_nested_list);
    if let Some(last_of_own_text) = own_text.last() {
        into.push(Block::of_list_item_text(
            item,
            own_text,
            last_of_own_text,
            nesting,
            source,
            definitions,
        ));
    }
    for child in nested {
        push_blocks(child, nesting + 1, source, definitions, into);
    }
}

fn collect_definitions<'a>(node: &'a Node, source: &'a str, into: &mut HashMap<&'a str, &'a str>) {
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
        Node::Yaml(yaml) => Cow::Owned(fenced_yaml(&yaml.value)),
        _ => dedented(verbatim, indent_of(node, source)),
    }
}

fn indent_of(node: &Node, source: &str) -> usize {
    let start = position_of(node).start.offset;
    let line_start = source[..start]
        .rfind(['\n', '\r'])
        .map_or(0, |line_ending| line_ending + 1);
    source[line_start..start]
        .chars()
        .fold(0, |column, character| match character {
            '\t' => (column / TAB_STOP + 1) * TAB_STOP,
            _ => column + 1,
        })
}

pub(super) fn dedented(verbatim: &str, indent: usize) -> Cow<'_, str> {
    if indent == 0 {
        return Cow::Borrowed(verbatim);
    }
    Cow::Owned(
        lines_of(verbatim)
            .enumerate()
            .map(|(index, line)| match index {
                0 => Cow::Borrowed(line),
                _ => as_written_outside(line, indent),
            })
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

pub(super) fn lines_of(text: &str) -> impl Iterator<Item = &str> {
    text.split("\r\n").flat_map(|line| line.split(['\r', '\n']))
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
    let body = lines_of(&source[position_of(first).start.offset..position_of(last).end.offset])
        .enumerate()
        .map(|(index, line)| match index {
            0 => Cow::Borrowed(line),
            _ => as_written_outside(line, FOOTNOTE_CONTINUATION_INDENT),
        })
        .collect::<Vec<_>>()
        .join("\n");
    match first {
        Node::Paragraph(_) => format!("{marker} {body}"),
        _ => format!("{marker}\n\n{body}"),
    }
}

fn as_written_outside(line: &str, indent: usize) -> Cow<'_, str> {
    let mut column = 0;
    let mut consumed = 0;
    for character in line.chars() {
        if column >= indent {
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
    if column < indent && !rest.trim().is_empty() {
        return lazy_continuation(rest);
    }
    match column.saturating_sub(indent) {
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

pub(super) fn position_of(node: &Node) -> &markdown::unist::Position {
    node.position()
        .expect("markdown parsed from source positions every node")
}

pub(super) fn escaped(text: &str) -> String {
    text.chars()
        .flat_map(|character| {
            let escape = character.is_ascii_punctuation().then_some('\\');
            escape.into_iter().chain(std::iter::once(character))
        })
        .collect()
}

pub(super) fn rendered_for_display<'a>(
    nodes: impl IntoIterator<Item = &'a Node>,
    body: &str,
    definitions: &Definitions,
    images: &ImagesRef,
) -> String {
    with_images_as_alt_text(
        &rendered_with_its_definitions(nodes, body, definitions),
        images,
    )
}

fn rendered_with_its_definitions<'a>(
    nodes: impl IntoIterator<Item = &'a Node>,
    body: &str,
    definitions: &Definitions,
) -> String {
    let mut references = Vec::new();
    for node in nodes {
        collect_references(node, &mut references);
    }
    let in_scope: Vec<&str> = references
        .into_iter()
        .filter_map(|identifier| definitions.verbatim.get(identifier).copied())
        .collect();
    if in_scope.is_empty() {
        return body.to_owned();
    }
    format!("{body}\n\n{}", in_scope.join("\n"))
}

pub(super) fn parsed(source: &str) -> Node {
    to_mdast(source, &ParseOptions::gfm())
        .expect("markdown parses without error unless MDX is enabled")
}

pub fn markdown_as_plain_text(source: &str) -> String {
    parsed(source)
        .children()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(plain_text)
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn plain_text(node: &Node) -> String {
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
        Node::Image(_) | Node::ImageReference(_) => alt_of(node).to_owned(),
        Node::Html(html) => text_of_raw_html(&html.value),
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
    fn of(node: &Node, nesting: usize, source: &str, definitions: &Definitions) -> Self {
        let verbatim = verbatim(node, source);
        let first_line = position_of(node).start.line;
        let images = match node {
            Node::Paragraph(_) => {
                ImagesRef::of(node, source, &definitions.images, definitions.is_attached)
            }
            _ => ImagesRef::None,
        };
        let table =
            Table::of(node, source, definitions).or_else(|| FrontMatter::of(node).map(Table::from));
        Self {
            kind: BlockKind::of(node),
            lines: lines_spanned(first_line, verbatim),
            source: Arc::from(verbatim),
            accessible_name: Arc::from(plain_text(node)),
            rendered: Arc::from(rendered_for_display(
                [node],
                &rendered_body(node, verbatim, source),
                definitions,
                &images,
            )),
            nesting,
            table,
            images,
        }
    }

    fn of_list_item_text(
        item: &Node,
        own_text: &[Node],
        last_of_own_text: &Node,
        nesting: usize,
        source: &str,
        definitions: &Definitions,
    ) -> Self {
        let start = position_of(item).start.offset;
        let end = position_of(last_of_own_text).end.offset;
        let verbatim = source[start..end].trim_end();
        Self {
            kind: BlockKind::ListItem,
            lines: lines_spanned(position_of(item).start.line, verbatim),
            source: Arc::from(verbatim),
            accessible_name: Arc::from(
                own_text
                    .iter()
                    .map(plain_text)
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
            rendered: Arc::from(rendered_for_display(
                own_text,
                &dedented(verbatim, indent_of(item, source)),
                definitions,
                &ImagesRef::None,
            )),
            nesting,
            table: None,
            images: ImagesRef::None,
        }
    }
}

fn lines_spanned(first_line: usize, verbatim: &str) -> RangeInclusive<usize> {
    first_line..=first_line + verbatim.matches('\n').count()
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
            Node::Yaml(_) => Self::FrontMatter,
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

    fn nested_outline(doc: &MarkdownDoc) -> Vec<(BlockKind, usize, RangeInclusive<usize>, &str)> {
        doc.blocks()
            .iter()
            .map(|block| {
                (
                    block.kind,
                    block.nesting,
                    block.lines.clone(),
                    &*block.source,
                )
            })
            .collect()
    }

    #[test]
    fn each_list_item_at_every_depth_is_its_own_block_holding_its_own_text() {
        let doc = MarkdownDoc::parse(
            "1. first\n2. second\n   - nested\n     - deeper\n       still\n   - sibling\n\nAfter.\n",
        );

        assert_eq!(
            nested_outline(&doc),
            [
                (BlockKind::ListItem, 0, 1..=1, "1. first"),
                (BlockKind::ListItem, 0, 2..=2, "2. second"),
                (BlockKind::ListItem, 1, 3..=3, "- nested"),
                (BlockKind::ListItem, 2, 4..=5, "- deeper\n       still"),
                (BlockKind::ListItem, 1, 6..=6, "- sibling"),
                (BlockKind::Paragraph, 0, 8..=8, "After."),
            ]
        );
    }

    #[test]
    fn what_follows_a_nested_list_inside_an_item_is_a_block_at_the_nested_depth() {
        let doc = MarkdownDoc::parse("- parent\n  - child\n\n  more\n");

        assert_eq!(
            nested_outline(&doc),
            [
                (BlockKind::ListItem, 0, 1..=1, "- parent"),
                (BlockKind::ListItem, 1, 2..=2, "- child"),
                (BlockKind::Paragraph, 1, 4..=4, "more"),
            ]
        );
    }

    #[test]
    fn an_item_opening_straight_into_a_nested_list_has_no_text_of_its_own() {
        let doc = MarkdownDoc::parse("- - inner\n");

        assert_eq!(
            nested_outline(&doc),
            [(BlockKind::ListItem, 1, 1..=1, "- inner")]
        );
    }

    #[test]
    fn a_parent_item_renders_with_the_definitions_its_own_text_references() {
        let doc = MarkdownDoc::parse("- see [a][x]\n  - and [b][y]\n\n[x]: /x\n[y]: /y\n");

        assert_eq!(&*doc.blocks()[0].rendered, "- see [a][x]\n\n[x]: /x");
        assert_eq!(&*doc.blocks()[0].accessible_name, "see a");
    }

    #[test]
    fn a_docs_images_are_in_block_order_then_in_order_within_their_block() {
        let doc = MarkdownDoc::parse(
            "![a](a.png)\n\nSee ![b](b.png) and ![c](c.png).\n\n| x | y |\n| - | - |\n| ![d](d.png) | ![e](e.png) |\n| ![f](f.png) | z |\n\n![g](g.png)\n",
        );

        let images: Vec<_> = doc
            .images_in_order()
            .map(|(block, image)| (block, &*image.name))
            .collect();
        assert_eq!(
            images,
            [
                (0, "a.png"),
                (1, "b.png"),
                (1, "c.png"),
                (2, "d.png"),
                (2, "e.png"),
                (2, "f.png"),
                (3, "g.png"),
            ]
        );
    }

    #[test]
    fn a_table_s_leaf_refs_are_its_cells_row_by_row_and_every_other_block_is_its_own() {
        let doc = MarkdownDoc::parse("Intro\n\n| x | y |\n| - | - |\n| a | b |\n\nOutro\n");

        let refs: Vec<_> = doc
            .leaf_refs()
            .map(|(doc_ref, referenced)| (doc_ref, referenced.rendered()))
            .collect();
        assert_eq!(
            refs,
            [
                (DocRef::block(0), "Intro"),
                (DocRef::cell(1, 0, 0), "x"),
                (DocRef::cell(1, 0, 1), "y"),
                (DocRef::cell(1, 1, 0), "a"),
                (DocRef::cell(1, 1, 1), "b"),
                (DocRef::block(2), "Outro"),
            ]
        );
    }

    #[test]
    fn a_ref_resolves_to_its_block_or_cell_and_a_ref_past_the_doc_to_nothing() {
        let doc = MarkdownDoc::parse("Intro\n\n| x | y |\n| - | - |\n| a | b |\n");

        let rendered = |doc_ref| doc.resolve(doc_ref).map(Referenced::rendered);
        assert_eq!(rendered(DocRef::block(0)), Some("Intro"));
        assert_eq!(rendered(DocRef::cell(1, 1, 0)), Some("a"));
        assert!(matches!(
            doc.resolve(DocRef::block(1)),
            Some(Referenced::Block(block)) if block.kind == BlockKind::Table
        ));
        assert_eq!(rendered(DocRef::cell(1, 2, 0)), None);
        assert_eq!(rendered(DocRef::cell(0, 0, 0)), None);
        assert_eq!(rendered(DocRef::block(2)), None);
    }

    #[test]
    fn only_a_table_block_carries_a_table() {
        let doc = MarkdownDoc::parse(EVERY_BLOCK);

        let with_table: Vec<_> = doc
            .blocks()
            .iter()
            .filter(|block| block.table.is_some())
            .map(|block| block.kind)
            .collect();
        assert_eq!(with_table, [BlockKind::Table]);
    }

    fn image_names(block: &Block) -> Vec<&str> {
        match &block.images {
            ImagesRef::Standalone(images) => images.iter().map(|image| &*image.name).collect(),
            ImagesRef::None | ImagesRef::InText(_) => Vec::new(),
        }
    }

    #[test]
    fn an_image_without_an_attachment_is_left_as_alt_text() {
        let doc = MarkdownDoc::parse_with_attachments(
            "![queue](queue.png)\n\nSee ![queue](queue.png) and ![logo](logo.png).\n",
            &|name| name == "logo.png",
        );

        assert_eq!(doc.blocks()[0].images, ImagesRef::None);
        assert_eq!(&*doc.blocks()[0].rendered, "queue");
        assert_eq!(doc.blocks()[1].images.all().len(), 1);
        assert_eq!(&*doc.blocks()[1].images.all()[0].name, "logo.png");
        assert_eq!(
            &*doc.blocks()[1].rendered,
            "See queue and 🖼\u{FE0F} *logo*."
        );
    }

    #[test]
    fn a_paragraph_of_only_images_carries_them_standalone_and_any_other_block_carries_none() {
        let doc = MarkdownDoc::parse(
            "![queue](shots/queue.png) ![detail][d]\n\nSee ![icon](icon.png) here.\n\n![logo](https://example.com/logo.png)\n\n- ![in a list](list.png)\n\n[d]: shots/detail.png\n",
        );

        let carried: Vec<_> = doc.blocks().iter().map(image_names).collect();
        assert_eq!(
            carried,
            [
                vec!["shots/queue.png", "shots/detail.png"],
                vec![],
                vec![],
                vec![]
            ]
        );
        assert_eq!(&*doc.blocks()[0].images.all()[0].alt, "queue");
        assert!(matches!(doc.blocks()[1].images, ImagesRef::InText(_)));
    }

    #[test]
    fn a_deeply_nested_item_renders_its_later_lines_as_if_it_stood_alone() {
        let doc = MarkdownDoc::parse(
            "- a\n  - b\n    - c\n\n      second paragraph of c\n\n      ```\n      code\n      ```\n",
        );

        let c = &doc.blocks()[2];
        assert_eq!(
            &*c.source,
            "- c\n\n      second paragraph of c\n\n      ```\n      code\n      ```"
        );
        assert_eq!(
            &*c.rendered,
            "- c\n\n  second paragraph of c\n\n  ```\n  code\n  ```"
        );
    }

    #[test]
    fn a_block_after_a_nested_list_renders_without_the_item_indent() {
        let doc = MarkdownDoc::parse("10. a\n    - b\n\n    ```\n    code\n    ```\n");

        assert_eq!(&*doc.blocks()[2].rendered, "```\ncode\n```");
    }

    #[test]
    fn a_table_after_a_nested_list_inside_an_item_is_a_table_block_of_its_own() {
        let doc = MarkdownDoc::parse("- a\n  - b\n\n  | x | y |\n  | - | - |\n");

        let table = &doc.blocks()[2];
        assert_eq!((table.kind, table.nesting), (BlockKind::Table, 1));
        assert_eq!(&*table.table.as_ref().unwrap().rows[0][1].source, "y");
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
            "See [the spec][S] and 🖼\u{FE0F} *logo*.\n\n[s]: https://example.com/spec\n[l]: logo.png"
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
        let mut children = parsed(rendered).children().cloned().unwrap_or_default();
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
            let root = parsed(case);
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
        let doc = MarkdownDoc::parse("- one\n  two\n\n| A | B |\n| - | - |\n| 1 | 2 |\n");

        let names: Vec<_> = doc
            .blocks()
            .iter()
            .map(|block| &*block.accessible_name)
            .collect();
        assert_eq!(names, ["one\ntwo", "A B 1 2"]);
        assert_eq!(
            &*doc.blocks()[1].table.as_ref().unwrap().rows[1][0].accessible_name,
            "1"
        );
    }

    #[test]
    fn an_accessible_name_reads_an_image_as_its_alt_text() {
        let doc = MarkdownDoc::parse(
            "# ![logo](logo.png) Obelus\n\nSee ![the queue][q] here.\n\n| ![cell](c.png) |\n| - |\n\n[q]: q.png\n",
        );

        assert_eq!(&*doc.blocks()[0].accessible_name, "logo Obelus");
        assert_eq!(&*doc.blocks()[1].accessible_name, "See the queue here.");
        assert_eq!(
            &*doc.blocks()[2].table.as_ref().unwrap().rows[0][0].accessible_name,
            "cell"
        );
    }

    #[test]
    fn an_image_drawn_in_text_reads_as_its_alt_without_the_mark_drawn_before_it() {
        let doc = MarkdownDoc::parse_with_attachments("See ![the queue](q.png) here.\n", &|name| {
            name == "q.png"
        });

        assert!(matches!(doc.blocks()[0].images, ImagesRef::InText(_)));
        assert_eq!(&*doc.blocks()[0].accessible_name, "See the queue here.");
    }

    #[test]
    fn an_accessible_name_reads_raw_html_as_its_text_without_tags() {
        let doc = MarkdownDoc::parse(
            "<div align=\"center\">\n  <b>Obelus</b>\n</div>\n\nA <em>marked</em> word.<!-- note -->\n",
        );

        let names: Vec<_> = doc
            .blocks()
            .iter()
            .map(|block| &*block.accessible_name)
            .collect();
        assert_eq!(names, ["Obelus", "A marked word."]);
    }

    #[test]
    fn a_table_cell_reads_raw_html_as_its_text_without_tags() {
        let doc = MarkdownDoc::parse("| <b>bold</b> cell |\n| - |\n");

        assert_eq!(
            &*doc.blocks()[0].table.as_ref().unwrap().rows[0][0].accessible_name,
            "bold cell"
        );
    }

    #[test]
    fn a_block_of_only_an_html_comment_has_an_empty_accessible_name() {
        let doc = MarkdownDoc::parse("<!-- note -->\n");

        assert_eq!(&*doc.blocks()[0].accessible_name, "");
    }

    #[test]
    fn markdown_as_plain_text_reads_images_and_raw_html_the_same_way() {
        assert_eq!(
            markdown_as_plain_text("Shipped ![the queue](q.png).\n\n<p>Then <b>review</b>.</p>\n"),
            "Shipped the queue. Then review."
        );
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
