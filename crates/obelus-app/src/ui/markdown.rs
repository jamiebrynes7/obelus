use gpui_kit::component::text::TextView;
use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, Role, SharedString, Styled, TestSupportExt, div,
    prelude::*,
};
use obelus_protocol::Annotation;

use crate::content::{Block, BlockKind, MarkdownDoc};
use crate::ui::annotation::recorded_location;
use crate::ui::recorded_decision::recorded_annotation;

pub fn markdown_doc(doc: &MarkdownDoc, recorded: &[Annotation], cx: &App) -> AnyElement {
    let mut placed: Vec<Vec<AnyElement>> = doc.blocks().iter().map(|_| Vec::new()).collect();
    let mut unplaced = Vec::new();
    for (index, annotation) in recorded.iter().enumerate() {
        let card = recorded_annotation(
            ("recorded-annotation", index),
            recorded_location(annotation),
            &annotation.comment,
            cx,
        );
        match doc
            .blocks()
            .iter()
            .position(|block| anchors(annotation, block))
        {
            Some(block) => placed[block].push(card),
            None => unplaced.push(card),
        }
    }
    div()
        .id("markdown-doc")
        .role(Role::Document)
        .test_support()
        .flex()
        .flex_col()
        .gap_3()
        .p_6()
        .children(doc.blocks().iter().zip(placed).enumerate().flat_map(
            |(index, (block, cards))| {
                std::iter::once(markdown_block(index, block).into_any_element()).chain(cards)
            },
        ))
        .children(unplaced)
        .into_any_element()
}

fn anchors(annotation: &Annotation, block: &Block) -> bool {
    let [first, last] = <[u32; 2]>::from(annotation.lines);
    usize::try_from(first).is_ok_and(|first| first == *block.lines.start())
        && usize::try_from(last).is_ok_and(|last| last == *block.lines.end())
}

fn markdown_block(index: usize, block: &Block) -> impl IntoElement + use<> {
    div()
        .id(("block", index))
        .role(role(block.kind))
        .test_support()
        .aria_label(SharedString::from(block.text.clone()))
        .child(TextView::markdown(
            ("block-text", index),
            SharedString::from(block.rendered.clone()),
        ))
}

fn role(kind: BlockKind) -> Role {
    match kind {
        BlockKind::Heading => Role::Heading,
        BlockKind::Paragraph => Role::Paragraph,
        BlockKind::ListItem => Role::ListItem,
        BlockKind::Code => Role::Code,
        BlockKind::Table => Role::Table,
        BlockKind::Quote => Role::Blockquote,
        BlockKind::Rule => Role::Splitter,
        BlockKind::Other => Role::GenericContainer,
    }
}
