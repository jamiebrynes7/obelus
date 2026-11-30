use gpui_kit::component::text::TextView;
use gpui_kit::{
    AnyElement, IntoElement, ParentElement, Role, SharedString, Styled, TestSupportExt, div,
    prelude::*,
};

use crate::content::{Block, BlockKind, MarkdownDoc};

pub fn markdown_doc(doc: &MarkdownDoc) -> AnyElement {
    div()
        .id("markdown-doc")
        .role(Role::Document)
        .test_support()
        .flex()
        .flex_col()
        .gap_3()
        .p_6()
        .children(
            doc.blocks()
                .iter()
                .enumerate()
                .map(|(index, block)| markdown_block(index, block)),
        )
        .into_any_element()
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
