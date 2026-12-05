use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme, Icon, Sizable};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, IntoElement, ParentElement, Pixels, Role,
    SharedString, Styled, TestSupportExt, div, prelude::*, px, relative, transparent_black,
};
use obelus_protocol::Annotation;

use crate::content::{AnnotatedDoc, BlockKind, MarkdownDoc};
use crate::ui::QueueWindow;
use crate::ui::annotation::{AnnotationDraft, BlockAnchor, recorded_location};
use crate::ui::annotation_card::AnnotationCard;
use crate::ui::content::OpenDecision;
use crate::ui::decision_draft::DecisionDraft;
use crate::ui::doc_rows::DocRows;
use crate::ui::navigator::NavigatorColumn;
use crate::ui::recorded_decision::recorded_annotation;
use crate::ui::shown_doc::ShownDoc;
use crate::ui::table_of_contents::table_of_contents;

pub const READING_WIDTH: Pixels = px(720.);
const MARGIN_GAP: Pixels = px(48.);
const MARGIN_SHARE: f32 = 0.35;
const NARROWEST_MARGIN: Pixels = px(200.);
const WIDEST_MARGIN: Pixels = px(300.);
const OUTLINE_OUTSET: Pixels = px(4.);
const COMMENTED_MARK_INSET: Pixels = px(8.);
const LOCATED_FRAME_INSET: Pixels = px(5.);
const BLOCK_GROUP: &str = "doc-block";

#[derive(Debug, Clone, PartialEq, Eq)]
struct CommentsByBlock<Card> {
    on_block: Vec<Vec<Card>>,
    unplaced: Vec<Card>,
}

impl<Card> CommentsByBlock<Card> {
    fn of(doc: &MarkdownDoc, cards: impl IntoIterator<Item = (Option<usize>, Card)>) -> Self {
        let mut on_block: Vec<Vec<Card>> = doc.blocks().iter().map(|_| Vec::new()).collect();
        let mut unplaced = Vec::new();
        for (block, card) in cards {
            match block.and_then(|block| on_block.get_mut(block)) {
                Some(placed) => placed.push(card),
                None => unplaced.push(card),
            }
        }
        Self { on_block, unplaced }
    }

    fn commented_blocks(&self) -> Vec<usize> {
        self.on_block
            .iter()
            .enumerate()
            .filter(|(_, cards)| !cards.is_empty())
            .map(|(block, _)| block)
            .collect()
    }
}

fn drafted_cards(draft: &DecisionDraft) -> impl Iterator<Item = (Option<usize>, &AnnotationDraft)> {
    draft.annotations().iter().filter_map(|annotation| {
        let block = annotation.anchor.on_block()?.block();
        Some((Some(block), annotation))
    })
}

pub fn annotate_view(
    shown: &ShownDoc,
    decision: Option<&OpenDecision>,
    navigator_column: NavigatorColumn,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let doc = &shown.annotated().doc;
    let (comments, commentable, commenting) = match decision {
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
            (CommentsByBlock::of(doc, cards), editable, commenting)
        }
        Some(OpenDecision::Decided(decision)) => {
            let cards = recorded_cards(shown.annotated(), &decision.ruling.annotations, cx);
            (CommentsByBlock::of(doc, cards), false, Vec::new())
        }
        None => (CommentsByBlock::of(doc, []), false, Vec::new()),
    };
    let commented = comments.commented_blocks();
    let contents = table_of_contents(
        shown,
        navigator_column,
        |block| commented.contains(&block),
        cx,
    );
    let block_count = doc.blocks().len();
    shown.comment_margin().forget_all_but(&commented);
    let placements = shown
        .comment_margin()
        .placements(&shown.rows(), block_count, &commented);
    let blocks = comments
        .on_block
        .into_iter()
        .enumerate()
        .map(|(index, cards)| {
            let state = match (commentable, commenting.contains(&index)) {
                (false, _) => BlockState::ReadOnly,
                (true, false) => BlockState::Commentable,
                (true, true) => BlockState::Commenting,
            };
            let commented = !cards.is_empty();
            let group = commented.then(|| {
                let nudge = placements.nudges.get(&index).copied().unwrap_or_default();
                margin_group(index, cards, nudge, block_count, shown, cx)
            });
            let previous = index
                .checked_sub(1)
                .map(|previous| doc.blocks()[previous].kind);
            doc_row(markdown_block(shown, index, state, commented, cx), group).map(|row| {
                match space_before(previous, doc.blocks()[index].kind) {
                    Spacing::None => row,
                    Spacing::WithinList => row.mt_1(),
                    Spacing::BetweenBlocks => row.mt_3(),
                }
            })
        });
    let unplaced = (!comments.unplaced.is_empty()).then(|| {
        doc_row(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .children(
                    comments
                        .unplaced
                        .into_iter()
                        .map(|card| comment_card(card, cx)),
                )
                .into_any_element(),
            None,
        )
        .mt_6()
    });
    let overhang = (placements.overhang > px(0.)).then(|| div().flex_none().h(placements.overhang));
    let document = DocRows::fill(
        div()
            .id("markdown-doc")
            .role(Role::Document)
            .test_support()
            .size_full()
            .overflow_y_scroll()
            .track_scroll(shown.scroll())
            .flex()
            .flex_col()
            .p_6(),
        blocks,
        overhang
            .map(IntoElement::into_any_element)
            .into_iter()
            .chain(unplaced.map(IntoElement::into_any_element)),
    );
    div()
        .size_full()
        .flex()
        .child(contents)
        .child(div().flex_1().min_w_0().h_full().child(document))
        .into_any_element()
}

fn doc_row(text: AnyElement, margin_group: Option<AnyElement>) -> Div {
    div()
        .flex_none()
        .w_full()
        .flex()
        .justify_center()
        .gap(MARGIN_GAP)
        .child(div().flex_1().min_w_0().max_w(READING_WIDTH).child(text))
        .child(
            div()
                .relative()
                .flex_none()
                .w(relative(MARGIN_SHARE))
                .min_w(NARROWEST_MARGIN)
                .max_w(WIDEST_MARGIN)
                .children(margin_group),
        )
}

fn margin_group(
    block: usize,
    cards: Vec<AnyElement>,
    nudge: Pixels,
    block_count: usize,
    shown: &ShownDoc,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let comment_margin = shown.comment_margin().clone();
    let located = comment_margin.is_located(block);
    let rows = shown.rows();
    div()
        .absolute()
        .top(nudge - LOCATED_FRAME_INSET)
        .left(-LOCATED_FRAME_INSET)
        .right(-LOCATED_FRAME_INSET)
        .on_children_prepainted(move |bounds, window, _| {
            if let Some(group) = bounds.first() {
                comment_margin.measured(block, *group, &rows, block_count, window);
            }
        })
        .child(
            div()
                .id(("comments-on-block", block))
                .test_support()
                .when(located, |group| group.aria_label("Located"))
                .flex()
                .flex_col()
                .gap_3()
                .p(LOCATED_FRAME_INSET - px(1.))
                .rounded_md()
                .border_1()
                .border_color(transparent_black())
                .when(located, |group| {
                    group.border_color(theme.info).bg(theme.info.opacity(0.08))
                })
                .children(cards.into_iter().map(|card| comment_card(card, cx))),
        )
        .into_any_element()
}

fn comment_card(card: AnyElement, cx: &App) -> AnyElement {
    div()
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
    commented: bool,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let theme = cx.theme();
    let block = &shown.annotated().doc.blocks()[index];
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
        .w_full()
        .when(is_ruled_heading(block.kind), |heading| {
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
            let rows = shown.rows();
            TextView::new(text).on_reveal(move |line, window, _| rows.bring_into_view(line, window))
        }))
        .when(commented, |block_div| {
            block_div.child(commented_mark(index, cx))
        })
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

fn commented_mark(block: usize, cx: &Context<QueueWindow>) -> AnyElement {
    div()
        .id("commented-block")
        .test_support()
        .absolute()
        .top_0()
        .left_full()
        .ml(COMMENTED_MARK_INSET)
        .child(
            Button::new("locate-comments")
                .xsmall()
                .ghost()
                .icon(Icon::new(IconName::MessageSquareText).text_color(cx.theme().info))
                .tooltip("Locate comments")
                .accessibility_label("Locate comments")
                .on_click(cx.listener(move |queue_window, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    queue_window.toggle_located_comments(block, cx)
                })),
        )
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

fn is_ruled_heading(kind: BlockKind) -> bool {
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
    fn each_card_sits_beside_its_block_in_order_and_unplaced_ones_are_kept_apart() {
        let doc = MarkdownDoc::parse("# A\n\nB\n\nC\n");

        let comments = CommentsByBlock::of(
            &doc,
            [
                (Some(1), "b1"),
                (None, "lost"),
                (Some(0), "a"),
                (Some(1), "b2"),
            ],
        );

        assert_eq!(
            comments,
            CommentsByBlock {
                on_block: vec![vec!["a"], vec!["b1", "b2"], vec![]],
                unplaced: vec!["lost"],
            }
        );
        assert_eq!(comments.commented_blocks(), [0, 1]);
    }

    #[test]
    fn a_card_on_a_block_past_the_end_is_unplaced() {
        let doc = MarkdownDoc::parse("A\n");

        assert_eq!(
            CommentsByBlock::of(&doc, [(Some(5), "far")]),
            CommentsByBlock {
                on_block: vec![vec![]],
                unplaced: vec!["far"],
            }
        );
    }
}
