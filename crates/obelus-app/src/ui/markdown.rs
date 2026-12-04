use gpui_kit::component::ActiveTheme;
use gpui_kit::component::text::TextView;
use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, Pixels, Role, SharedString, Styled,
    TestSupportExt, div, prelude::*, px,
};
use obelus_protocol::{Anchor, Annotation, FileLines};

use crate::content::{Block, BlockKind, MarkdownDoc};
use crate::ui::annotation::recorded_location;
use crate::ui::recorded_decision::recorded_annotation;

pub const READING_WIDTH: Pixels = px(720.);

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
        .max_w(READING_WIDTH)
        .p_6()
        .children(doc.blocks().iter().zip(placed).enumerate().flat_map(
            |(index, (block, cards))| {
                let previous = index
                    .checked_sub(1)
                    .map(|previous| doc.blocks()[previous].kind);
                std::iter::once(markdown_block(index, block, previous, cx).into_any_element())
                    .chain(
                        cards
                            .into_iter()
                            .map(|card| div().mt_2().child(card).into_any_element()),
                    )
            },
        ))
        .children(unplaced.into_iter().map(|card| div().mt_3().child(card)))
        .into_any_element()
}

fn anchors(annotation: &Annotation, block: &Block) -> bool {
    let Anchor::File(FileLines { lines, .. }) = &annotation.anchor else {
        return false;
    };
    let [first, last] = <[u32; 2]>::from(*lines);
    usize::try_from(first).is_ok_and(|first| first == *block.lines.start())
        && usize::try_from(last).is_ok_and(|last| last == *block.lines.end())
}

fn markdown_block(
    index: usize,
    block: &Block,
    previous: Option<BlockKind>,
    cx: &App,
) -> impl IntoElement + use<> {
    div()
        .id(("block", index))
        .role(role(block.kind))
        .test_support()
        .aria_label(SharedString::from(block.text.clone()))
        .map(|block_div| match space_before(previous, block.kind) {
            Spacing::None => block_div,
            Spacing::WithinList => block_div.mt_1(),
            Spacing::BetweenBlocks => block_div.mt_3(),
        })
        .when(is_section_heading(block.kind), |heading| {
            heading.pb_1().border_b_1().border_color(cx.theme().border)
        })
        .child(TextView::markdown(
            ("block-text", index),
            SharedString::from(block.rendered.clone()),
        ))
}

enum Spacing {
    None,
    WithinList,
    BetweenBlocks,
}

fn space_before(previous: Option<BlockKind>, kind: BlockKind) -> Spacing {
    match (previous, kind) {
        (None, _) => Spacing::None,
        (Some(BlockKind::ListItem), BlockKind::ListItem) => Spacing::WithinList,
        (Some(_), _) => Spacing::BetweenBlocks,
    }
}

fn is_section_heading(kind: BlockKind) -> bool {
    matches!(kind, BlockKind::Heading { depth: 1 | 2 })
}

fn role(kind: BlockKind) -> Role {
    match kind {
        BlockKind::Heading { .. } => Role::Heading,
        BlockKind::Paragraph => Role::Paragraph,
        BlockKind::ListItem => Role::ListItem,
        BlockKind::Code => Role::Code,
        BlockKind::Table => Role::Table,
        BlockKind::Quote => Role::Blockquote,
        BlockKind::Footnote => Role::DocFootnote,
        BlockKind::Rule => Role::Splitter,
        BlockKind::Other => Role::GenericContainer,
    }
}
