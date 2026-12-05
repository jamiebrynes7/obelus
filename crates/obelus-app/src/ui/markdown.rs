use gpui_kit::component::ActiveTheme;
use gpui_kit::component::text::TextView;
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Context, Div, ElementId, IntoElement, ParentElement,
    Pixels, Role, ScrollHandle, SharedString, Styled, TestSupportExt, Window, div, prelude::*, px,
    transparent_black,
};
use obelus_protocol::Annotation;

use crate::content::{AnnotatedDoc, BlockKind, MarkdownDoc};
use crate::ui::QueueWindow;
use crate::ui::annotation::{AnnotationDraft, BlockAnchor, recorded_location};
use crate::ui::annotation_card::AnnotationCard;
use crate::ui::content::OpenDecision;
use crate::ui::decision_draft::DecisionDraft;
use crate::ui::recorded_decision::recorded_annotation;
use crate::ui::shown_doc::ShownDoc;

pub const READING_WIDTH: Pixels = px(720.);
const OUTLINE_OUTSET: Pixels = px(4.);
const BLOCK_GROUP: &str = "doc-block";

fn scroll_line_into_view(scroll: &ScrollHandle, line: Bounds<Pixels>, window: &mut Window) {
    let viewport = scroll.bounds();
    if line.top() >= viewport.top() && line.bottom() <= viewport.bottom() {
        return;
    }
    let mut offset = scroll.offset();
    offset.y += viewport.center().y - line.center().y;
    scroll.set_offset(offset);
    window.refresh();
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum DocRow<Card> {
    Block(usize),
    Card(Card),
}

fn doc_rows<Card>(
    doc: &MarkdownDoc,
    cards: impl IntoIterator<Item = (Option<usize>, Card)>,
) -> Vec<DocRow<Card>> {
    let mut beneath: Vec<Vec<Card>> = doc.blocks().iter().map(|_| Vec::new()).collect();
    let mut unplaced = Vec::new();
    for (block, card) in cards {
        match block.and_then(|block| beneath.get_mut(block)) {
            Some(placed) => placed.push(card),
            None => unplaced.push(card),
        }
    }
    beneath
        .into_iter()
        .enumerate()
        .flat_map(|(block, cards)| {
            std::iter::once(DocRow::Block(block)).chain(cards.into_iter().map(DocRow::Card))
        })
        .chain(unplaced.into_iter().map(DocRow::Card))
        .collect()
}

fn drafted_cards(draft: &DecisionDraft) -> impl Iterator<Item = (Option<usize>, &AnnotationDraft)> {
    draft.annotations().iter().filter_map(|annotation| {
        let block = annotation.anchor.on_block()?.block();
        Some((Some(block), annotation))
    })
}

pub fn row_of_annotation(
    doc: &MarkdownDoc,
    draft: &DecisionDraft,
    annotation: &ElementId,
) -> Option<usize> {
    doc_rows(doc, drafted_cards(draft))
        .iter()
        .position(|row| matches!(row, DocRow::Card(card) if card.id == *annotation))
}

pub fn markdown_doc(
    shown: &ShownDoc,
    decision: Option<&OpenDecision>,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let doc = &shown.annotated().doc;
    let (rows, commentable, commenting) = match decision {
        Some(OpenDecision::Drafting(draft)) => {
            let editable = draft.is_editable();
            let commenting = blocks_with_unsaved_comments(draft);
            let cards = drafted_cards(draft).map(|(block, annotation)| {
                let card = div()
                    .id(annotation.id.clone())
                    .test_support()
                    .child(AnnotationCard::of(annotation, None, cx).render(editable, cx))
                    .into_any_element();
                (block, card)
            });
            (doc_rows(doc, cards), editable, commenting)
        }
        Some(OpenDecision::Decided(decision)) => {
            let cards = recorded_cards(shown.annotated(), &decision.ruling.annotations, cx);
            (doc_rows(doc, cards), false, Vec::new())
        }
        None => (doc_rows(doc, []), false, Vec::new()),
    };
    div()
        .id("markdown-doc")
        .role(Role::Document)
        .test_support()
        .size_full()
        .overflow_y_scroll()
        .track_scroll(shown.scroll())
        .flex()
        .flex_col()
        .p_6()
        .children(rows.into_iter().map(|row| match row {
            DocRow::Block(index) => {
                let state = match (commentable, commenting.contains(&index)) {
                    (false, _) => BlockState::ReadOnly,
                    (true, false) => BlockState::Commentable,
                    (true, true) => BlockState::Commenting,
                };
                markdown_block(shown, index, state, cx)
            }
            DocRow::Card(card) => comment_beneath_block(card, cx),
        }))
        .into_any_element()
}

fn comment_beneath_block(card: AnyElement, cx: &App) -> AnyElement {
    div()
        .flex_none()
        .max_w(READING_WIDTH)
        .mt_2()
        .ml_4()
        .pl_3()
        .border_l_2()
        .border_color(cx.theme().info)
        .child(card)
        .into_any_element()
}

fn blocks_with_unsaved_comments(draft: &DecisionDraft) -> Vec<usize> {
    draft
        .annotations()
        .iter()
        .filter(|annotation| !annotation.is_saved())
        .filter_map(|annotation| Some(annotation.anchor.on_block()?.block()))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockState {
    ReadOnly,
    Commentable,
    Commenting,
}

fn recorded_cards(
    annotated: &AnnotatedDoc,
    recorded: &[Annotation],
    cx: &App,
) -> Vec<(Option<usize>, AnyElement)> {
    recorded
        .iter()
        .enumerate()
        .map(|(index, annotation)| {
            let block = BlockAnchor::of_recorded(annotation, &annotated.doc, &annotated.path)
                .map(|anchor| anchor.block());
            let location = block.is_none().then(|| recorded_location(annotation));
            let card = recorded_annotation(
                ("recorded-annotation", index),
                location,
                &annotation.comment,
                cx,
            );
            (block, card)
        })
        .collect()
}

fn markdown_block(
    shown: &ShownDoc,
    index: usize,
    state: BlockState,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let theme = cx.theme();
    let doc = &shown.annotated().doc;
    let block = &doc.blocks()[index];
    let previous = index
        .checked_sub(1)
        .map(|previous| doc.blocks()[previous].kind);
    let state = if block.kind.takes_comments() {
        state
    } else {
        BlockState::ReadOnly
    };
    div()
        .id(("block", index))
        .role(role(block.kind))
        .test_support()
        .aria_label(SharedString::from(block.accessible_name.clone()))
        .group(BLOCK_GROUP)
        .relative()
        .flex_none()
        .max_w(READING_WIDTH)
        .map(|block_div| match space_before(previous, block.kind) {
            Spacing::None => block_div,
            Spacing::WithinList => block_div.mt_1(),
            Spacing::BetweenBlocks => block_div.mt_3(),
        })
        .when(is_section_heading(block.kind), |heading| {
            heading.pb_1().border_b_1().border_color(theme.border)
        })
        .when(state != BlockState::ReadOnly, |block_div| {
            block_div.cursor_pointer().on_click(cx.listener(
                move |queue_window, _: &ClickEvent, window, cx| {
                    queue_window.annotate_block(index, window, cx)
                },
            ))
        })
        .children(shown.block_text(index).map(|text| {
            let scroll = shown.scroll().clone();
            TextView::new(text)
                .on_reveal(move |line, window, _| scroll_line_into_view(&scroll, line, window))
        }))
        .children(match state {
            BlockState::ReadOnly => None,
            BlockState::Commentable => Some(
                block_outline()
                    .border_color(transparent_black())
                    .group_hover(BLOCK_GROUP, |hovered| {
                        hovered
                            .border_color(theme.info)
                            .bg(theme.info.opacity(0.08))
                    })
                    .into_any_element(),
            ),
            BlockState::Commenting => Some(
                block_outline()
                    .id("commenting-block")
                    .test_support()
                    .border_dashed()
                    .border_color(theme.info)
                    .bg(theme.info.opacity(0.08))
                    .into_any_element(),
            ),
        })
        .into_any_element()
}

fn block_outline() -> Div {
    div()
        .absolute()
        .top(-OUTLINE_OUTSET)
        .bottom(-OUTLINE_OUTSET)
        .left(-OUTLINE_OUTSET)
        .right(-OUTLINE_OUTSET)
        .rounded_md()
        .border_1()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_card_follows_its_block_in_order_and_unplaced_ones_come_last() {
        let doc = MarkdownDoc::parse("# A\n\nB\n\nC\n");

        let rows = doc_rows(
            &doc,
            [
                (Some(1), "b1"),
                (None, "lost"),
                (Some(0), "a"),
                (Some(1), "b2"),
            ],
        );

        assert_eq!(
            rows,
            [
                DocRow::Block(0),
                DocRow::Card("a"),
                DocRow::Block(1),
                DocRow::Card("b1"),
                DocRow::Card("b2"),
                DocRow::Block(2),
                DocRow::Card("lost"),
            ]
        );
    }

    #[test]
    fn a_card_on_a_block_past_the_end_is_unplaced() {
        let doc = MarkdownDoc::parse("A\n");

        assert_eq!(
            doc_rows(&doc, [(Some(5), "far")]),
            [DocRow::Block(0), DocRow::Card("far")]
        );
    }
}
