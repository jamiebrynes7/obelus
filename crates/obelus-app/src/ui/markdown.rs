use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme, Icon, Sizable};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, IntoElement, ParentElement, Pixels, Role,
    SharedString, Styled, TestSupportExt, div, prelude::*, px, relative, transparent_black,
};
use obelus_protocol::Annotation;

use crate::content::{BlockKind, CellAlignment, MarkdownDoc, RowPlace, SpotImages, Table};
use crate::ui::QueueWindow;
use crate::ui::annotation::{AnnotationDraft, DocAnchor, DocSpot, recorded_location};
use crate::ui::annotation_card::AnnotationCard;
use crate::ui::content::OpenDecision;
use crate::ui::decision_draft::DecisionDraft;
use crate::ui::doc_rows::DocRows;
use crate::ui::drawn_image::drawn_image_row;
use crate::ui::image_regions::{OutlinedRegions, RecordedRegion, recorded_regions};
use crate::ui::navigator::NavigatorColumn;
use crate::ui::recorded_decision::recorded_annotation;
use crate::ui::shown_doc::{ShownDoc, SpotContent};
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
const CELL_GROUP: &str = "doc-table-cell";
const NESTED_LIST_INDENT: f32 = 24.;
const COMMENT_ON_WHOLE_TOP: Pixels = px(28.);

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

fn drafted_cards<'a>(
    shown: &ShownDoc,
    draft: &'a DecisionDraft,
) -> impl Iterator<Item = (Option<usize>, &'a AnnotationDraft)> {
    let lightboxed = shown.lightboxed();
    draft.annotations().iter().filter_map(move |annotation| {
        let anchor = annotation.anchor.on_doc()?;
        let shown_in_lightbox =
            lightboxed.is_some_and(|lightbox| lightbox.region_of(anchor).is_some());
        (!shown_in_lightbox).then_some((Some(anchor.block()), annotation))
    })
}

fn outlined_in(draft: &DecisionDraft) -> OutlinedRegions<'_> {
    OutlinedRegions::of(draft.annotations().iter().filter_map(|annotation| {
        let anchor = annotation.anchor.on_doc()?;
        Some((anchor.block(), anchor.image_region()?))
    }))
}

pub fn annotate_view(
    shown: &ShownDoc,
    decision: Option<&OpenDecision>,
    navigator_column: NavigatorColumn,
    scale_factor: f32,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let doc = &shown.annotated().doc;
    let recorded = match decision {
        Some(OpenDecision::Decided(decision)) => {
            recorded_regions(shown.annotated(), &decision.ruling.annotations)
        }
        Some(OpenDecision::Drafting(_)) | None => Vec::new(),
    };
    let (comments, commentable, commenting, outlined) = match decision {
        Some(OpenDecision::Drafting(draft)) => {
            let editable = draft.is_editable();
            let commenting = spots_with_unsaved_comments(draft);
            let cards = drafted_cards(shown, draft).map(|(block, annotation)| {
                let location = annotation
                    .anchor
                    .on_doc()
                    .and_then(|anchor| anchor.location(doc));
                let card = div()
                    .id(annotation.id.clone())
                    .test_support()
                    .child(AnnotationCard::of(annotation, location, cx).render(editable, cx))
                    .into_any_element();
                (block, card)
            });
            (
                CommentsByBlock::of(doc, cards),
                editable,
                commenting,
                outlined_in(draft),
            )
        }
        Some(OpenDecision::Decided(decision)) => {
            let cards = recorded_cards(shown, &decision.ruling.annotations, cx);
            let outlined = OutlinedRegions::of(recorded.iter().map(RecordedRegion::outlined));
            (CommentsByBlock::of(doc, cards), false, Vec::new(), outlined)
        }
        None => (
            CommentsByBlock::of(doc, []),
            false,
            Vec::new(),
            OutlinedRegions::default(),
        ),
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
            let state = spot_state(commentable, &commenting, DocSpot::block(index));
            let commented = !cards.is_empty();
            let group = commented.then(|| {
                let nudge = placements.nudges.get(&index).copied().unwrap_or_default();
                margin_group(index, cards, nudge, block_count, shown, cx)
            });
            let previous = index
                .checked_sub(1)
                .map(|previous| doc.blocks()[previous].kind);
            let block = BlockView {
                index,
                state,
                commented,
                commentable,
                scale_factor,
            };
            doc_row(
                markdown_block(shown, block, &commenting, &outlined, cx),
                group,
            )
            .map(
                |row| match space_before(previous, doc.blocks()[index].kind) {
                    Spacing::None => row,
                    Spacing::WithinList => row.mt_1(),
                    Spacing::BetweenBlocks => row.mt_3(),
                },
            )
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

fn spots_with_unsaved_comments(draft: &DecisionDraft) -> Vec<DocSpot> {
    draft
        .annotations()
        .iter()
        .filter(|annotation| !annotation.is_saved())
        .filter_map(|annotation| Some(annotation.anchor.on_doc()?.spot()))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockState {
    ReadOnly,
    Commentable,
    Commenting,
}

fn spot_state(commentable: bool, commenting: &[DocSpot], spot: DocSpot) -> BlockState {
    match (commentable, commenting.contains(&spot)) {
        (false, _) => BlockState::ReadOnly,
        (true, false) => BlockState::Commentable,
        (true, true) => BlockState::Commenting,
    }
}

#[derive(Debug, Clone, Copy)]
struct BlockView {
    index: usize,
    state: BlockState,
    commented: bool,
    commentable: bool,
    scale_factor: f32,
}

fn recorded_cards(
    shown: &ShownDoc,
    recorded: &[Annotation],
    cx: &App,
) -> Vec<(Option<usize>, AnyElement)> {
    let annotated = shown.annotated();
    let lightboxed = shown.lightboxed();
    recorded
        .iter()
        .enumerate()
        .filter_map(|(index, annotation)| {
            let anchor = DocAnchor::of_recorded(annotation, &annotated.doc, &annotated.path);
            let shown_in_lightbox = anchor.as_ref().is_some_and(|anchor| {
                lightboxed.is_some_and(|lightbox| lightbox.region_of(anchor).is_some())
            });
            if shown_in_lightbox {
                return None;
            }
            let (block, location) = match anchor {
                Some(anchor) => (Some(anchor.block()), anchor.location(&annotated.doc)),
                None => (None, Some(recorded_location(annotation))),
            };
            let card = recorded_annotation(
                ("recorded-annotation", index),
                location,
                &annotation.comment,
                cx,
            );
            Some((block, card))
        })
        .collect()
}

fn markdown_block(
    shown: &ShownDoc,
    view: BlockView,
    commenting: &[DocSpot],
    outlined: &OutlinedRegions,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let theme = cx.theme();
    let index = view.index;
    let block = &shown.annotated().doc.blocks()[index];
    let takes_comments = block.kind.takes_comments();
    let state = if takes_comments {
        view.state
    } else {
        BlockState::ReadOnly
    };
    let is_table = block.table.is_some();
    let draws_images = shown.images_replace_text_at(DocSpot::block(index), &block.images);
    let body_claimed_by_finer_targets = is_table || draws_images;
    let cells_commentable = view.commentable && takes_comments;
    div()
        .id(("block", index))
        .role(role(block.kind))
        .test_support()
        .aria_label(SharedString::from(block.accessible_name.clone()))
        .group(BLOCK_GROUP)
        .relative()
        .ml(px(NESTED_LIST_INDENT * block.nesting as f32))
        .when(is_ruled_heading(block.kind), |heading| {
            heading.pb_1().border_b_1().border_color(theme.border)
        })
        .when(
            state != BlockState::ReadOnly && !body_claimed_by_finer_targets,
            |block_div| {
                block_div.cursor_pointer().on_click(cx.listener(
                    move |queue_window, _: &ClickEvent, window, cx| {
                        queue_window.annotate_spot(DocSpot::block(index), window, cx)
                    },
                ))
            },
        )
        .map(|block_div| {
            if let Some(table) = &block.table {
                block_div.child(table_grid(
                    shown,
                    table,
                    TableView {
                        index,
                        commentable: cells_commentable,
                        scale_factor: view.scale_factor,
                    },
                    commenting,
                    outlined,
                    cx,
                ))
            } else {
                block_div.children(spot_content(
                    shown,
                    DocSpot::block(index),
                    &block.images,
                    outlined,
                    CellAlignment::Start,
                    view.scale_factor,
                    cx,
                ))
            }
        })
        .when(view.commented, |block_div| {
            block_div.child(commented_mark(index, cx))
        })
        .when(is_table && state != BlockState::ReadOnly, |block_div| {
            block_div.child(comment_on_whole(
                index,
                "comment-on-whole-table",
                IconName::Table,
                "Comment on the whole table",
                cx,
            ))
        })
        .when(draws_images && state != BlockState::ReadOnly, |block_div| {
            block_div.child(comment_on_whole(
                index,
                "comment-on-whole-image",
                IconName::Image,
                "Comment on the whole image",
                cx,
            ))
        })
        .children(spot_outline(
            framed_state(state, body_claimed_by_finer_targets),
            BLOCK_GROUP,
            "commenting-block",
            -OUTLINE_OUTSET,
            cx,
        ))
        .into_any_element()
}

fn framed_state(state: BlockState, body_claimed_by_finer_targets: bool) -> BlockState {
    match (state, body_claimed_by_finer_targets) {
        (BlockState::Commentable, true) => BlockState::ReadOnly,
        (state, _) => state,
    }
}

fn spot_outline(
    state: BlockState,
    group: &'static str,
    commenting_id: &'static str,
    outset: Pixels,
    cx: &App,
) -> Option<AnyElement> {
    let theme = cx.theme();
    match state {
        BlockState::ReadOnly => None,
        BlockState::Commentable => Some(
            spot_frame(outset)
                .border_color(transparent_black())
                .group_hover(group, |hovered| {
                    hovered
                        .border_color(theme.info)
                        .bg(theme.info.opacity(0.08))
                })
                .into_any_element(),
        ),
        BlockState::Commenting => Some(
            spot_frame(outset)
                .id(commenting_id)
                .test_support()
                .border_dashed()
                .border_color(theme.info)
                .bg(theme.info.opacity(0.08))
                .into_any_element(),
        ),
    }
}

#[derive(Debug, Clone, Copy)]
struct TableView {
    index: usize,
    commentable: bool,
    scale_factor: f32,
}

fn table_grid(
    shown: &ShownDoc,
    table: &Table,
    view: TableView,
    commenting: &[DocSpot],
    outlined: &OutlinedRegions,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let TableView {
        index,
        commentable,
        scale_factor,
    } = view;
    let theme = cx.theme();
    div()
        .w_full()
        .flex()
        .flex_col()
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .children(table.rows.iter().enumerate().map(|(row, cells)| {
            let is_header = table.row_place(row) == RowPlace::Header;
            div()
                .id(("table-row", row))
                .role(Role::Row)
                .test_support()
                .w_full()
                .flex()
                .when(is_header, |head| {
                    head.bg(theme.table_head)
                        .text_color(theme.table_head_foreground)
                })
                .when(!is_header, |body| {
                    body.border_t_1().border_color(theme.border)
                })
                .children((0..table.width().max(cells.len())).map(|position| {
                    let alignment = table
                        .alignments
                        .get(position)
                        .copied()
                        .unwrap_or(CellAlignment::Start);
                    let cell_box = div()
                        .id(("table-cell", position))
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .px_3()
                        .py_2()
                        .map(|cell_box| match alignment {
                            CellAlignment::Start => cell_box,
                            CellAlignment::Center => cell_box.text_center(),
                            CellAlignment::End => cell_box.text_right(),
                        })
                        .when(position > 0, |cell_box| {
                            cell_box.border_l_1().border_color(theme.border)
                        });
                    let Some(cell) = cells.get(position) else {
                        return cell_box.into_any_element();
                    };
                    let spot = DocSpot::cell(index, row, position);
                    let state = spot_state(commentable, commenting, spot);
                    cell_box
                        .role(if is_header {
                            Role::ColumnHeader
                        } else {
                            Role::Cell
                        })
                        .test_support()
                        .aria_label(SharedString::from(cell.accessible_name.clone()))
                        .group(CELL_GROUP)
                        .when(state != BlockState::ReadOnly, |cell| {
                            cell.cursor_pointer().on_click(cx.listener(
                                move |queue_window, _: &ClickEvent, window, cx| {
                                    cx.stop_propagation();
                                    queue_window.annotate_spot(spot, window, cx)
                                },
                            ))
                        })
                        .children(spot_content(
                            shown,
                            spot,
                            &cell.images,
                            outlined,
                            alignment,
                            scale_factor,
                            cx,
                        ))
                        .children(spot_outline(
                            state,
                            CELL_GROUP,
                            "commenting-cell",
                            px(0.),
                            cx,
                        ))
                        .into_any_element()
                }))
        }))
        .into_any_element()
}

fn comment_on_whole(
    block: usize,
    id: &'static str,
    icon: IconName,
    label: &'static str,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    div()
        .id("comment-on-whole")
        .test_support()
        .absolute()
        .top(COMMENT_ON_WHOLE_TOP)
        .left_full()
        .ml(COMMENTED_MARK_INSET)
        .child(
            Button::new(id)
                .xsmall()
                .ghost()
                .icon(Icon::new(icon).text_color(cx.theme().info))
                .tooltip(label)
                .accessibility_label(label)
                .on_click(
                    cx.listener(move |queue_window, _: &ClickEvent, window, cx| {
                        cx.stop_propagation();
                        queue_window.annotate_spot(DocSpot::block(block), window, cx)
                    }),
                ),
        )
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

fn spot_frame(outset: Pixels) -> Div {
    div()
        .absolute()
        .top(outset)
        .bottom(outset)
        .left(outset)
        .right(outset)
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

fn spot_content(
    shown: &ShownDoc,
    spot: DocSpot,
    images: &SpotImages,
    outlined: &OutlinedRegions,
    alignment: CellAlignment,
    scale_factor: f32,
    cx: &Context<QueueWindow>,
) -> Option<AnyElement> {
    let text_view = |text| {
        let rows = shown.rows();
        TextView::new(text)
            .on_reveal(move |line, window, _| rows.bring_into_view(line, window))
            .into_any_element()
    };
    let image_row = |images| {
        drawn_image_row(spot, images, outlined, scale_factor, cx).map(|row| match alignment {
            CellAlignment::Start => row,
            CellAlignment::Center => row.justify_center(),
            CellAlignment::End => row.justify_end(),
        })
    };
    Some(match shown.content_at(spot, images)? {
        SpotContent::Text(text) => text_view(text),
        SpotContent::Images(images) => image_row(images).into_any_element(),
        SpotContent::TextAndImages(text, images) => div()
            .flex()
            .flex_col()
            .gap_2()
            .child(text_view(text))
            .child(image_row(images))
            .into_any_element(),
    })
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
