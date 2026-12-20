use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme, Icon, Sizable};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Empty, IntoElement, ParentElement, Pixels, Role,
    SharedString, Styled, TestSupportExt, div, list, prelude::*, px, relative, transparent_black,
};
use obelus_protocol::Annotation;

use crate::content::{Block, BlockKind, CellAlignment, DocRef, MarkdownDoc, RowPlace, Table};
use crate::ui::QueueWindow;
use crate::ui::annotation::{AnnotationDraft, DocAnchor, recorded_location};
use crate::ui::annotation_card::AnnotationCard;
use crate::ui::annotation_id::AnnotationId;
use crate::ui::comments_column::{EmptyHint, ListedCard, comments_column};
use crate::ui::content::{ContentColumns, OpenDecision};
use crate::ui::decision_draft::DecisionDraft;
use crate::ui::drawn_image::drawn_image_row;
use crate::ui::excerpt::{Excerpt, excerpt};
use crate::ui::finished_annotation::{Frame, recorded_annotation};
use crate::ui::image_regions::{OutlinedRegions, RecordedRegion, recorded_regions};
use crate::ui::shown_doc::{ContentRef, ShownDoc};
use crate::ui::table_of_contents::table_of_contents;

const READING_WIDTH: Pixels = px(720.);
const MARK_GUTTER: Pixels = px(40.);
const OUTLINE_OUTSET: Pixels = px(4.);
const COMMENTED_MARK_INSET: Pixels = px(8.);
const BLOCK_GROUP: &str = "doc-block";
const ROW_HEADING_WIDTH: f32 = 0.25;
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

    fn into_listed(self) -> impl Iterator<Item = (Option<usize>, Card)> {
        let placed = self
            .on_block
            .into_iter()
            .enumerate()
            .flat_map(|(block, cards)| cards.into_iter().map(move |card| (Some(block), card)));
        placed.chain(self.unplaced.into_iter().map(|card| (None, card)))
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
) -> impl Iterator<Item = (&'a DocAnchor, &'a AnnotationDraft)> {
    let lightboxed = shown.lightboxed();
    draft.annotations().iter().filter_map(move |annotation| {
        let anchor = annotation.anchor.on_doc()?;
        let shown_in_lightbox =
            lightboxed.is_some_and(|lightbox| lightbox.region_of(anchor).is_some());
        (!shown_in_lightbox).then_some((anchor, annotation))
    })
}

fn excerpt_of(anchor: &DocAnchor, shown: &ShownDoc, cx: &App) -> Excerpt {
    excerpt(anchor, &shown.annotated().doc, |doc_ref| {
        shown.first_rendered_line(doc_ref, cx)
    })
}

fn outlined_in(draft: &DecisionDraft) -> OutlinedRegions {
    OutlinedRegions::of(draft.annotations().iter().filter_map(|annotation| {
        let anchor = annotation.anchor.on_doc()?;
        Some((anchor.block(), anchor.image_region()?))
    }))
}

pub fn annotate_view(
    shown: &ShownDoc,
    decision: Option<&OpenDecision>,
    columns: ContentColumns,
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
            let commenting = refs_with_unsaved_comments(draft);
            let cards = drafted_cards(shown, draft).map(|(anchor, annotation)| {
                let location = anchor.location(doc);
                let element = div()
                    .id(annotation.id)
                    .test_support()
                    .child(AnnotationCard::of(annotation, location, cx).render(
                        editable,
                        Frame::Card,
                        cx,
                    ))
                    .into_any_element();
                (
                    Some(anchor.block()),
                    (annotation.id, excerpt_of(anchor, shown, cx), element),
                )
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
        columns.navigator,
        |block| commented.contains(&block),
        cx,
    );
    shown.comments_list().forget_all_but(&commented);
    let inputs = BlockViewInputs {
        commentable,
        commenting,
        outlined,
        commented,
        scale_factor,
    };
    let rows = list(
        shown.block_list().clone(),
        cx.processor(
            move |queue_window, index, _, cx| match queue_window.shown_doc() {
                Some(shown) => block_row(shown, &inputs, index, cx),
                None => Empty.into_any_element(),
            },
        ),
    )
    .size_full()
    .px(MARK_GUTTER);
    let document = div()
        .id("markdown-doc")
        .role(Role::Document)
        .test_support()
        .size_full()
        .child(rows);
    let empty_hint = if commentable {
        EmptyHint::ClickToComment
    } else {
        EmptyHint::NoComments
    };
    div()
        .size_full()
        .flex()
        .child(contents)
        .child(div().flex_1().min_w_0().h_full().child(document))
        .child(comments_column(
            columns.comments,
            shown.comments_list(),
            comments
                .into_listed()
                .map(|(block, (id, excerpt, element))| ListedCard {
                    block,
                    id,
                    excerpt,
                    element,
                })
                .collect(),
            empty_hint,
            cx,
        ))
        .into_any_element()
}

struct BlockViewInputs {
    commentable: bool,
    commenting: Vec<DocRef>,
    outlined: OutlinedRegions,
    commented: Vec<usize>,
    scale_factor: f32,
}

fn block_row(
    shown: &ShownDoc,
    inputs: &BlockViewInputs,
    index: usize,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let blocks = shown.annotated().doc.blocks();
    let state = ref_state(inputs.commentable, &inputs.commenting, DocRef::block(index));
    let next = blocks.get(index + 1).map(|next| next.kind);
    let block = BlockView {
        index,
        state,
        commented: inputs.commented.contains(&index),
        commentable: inputs.commentable,
        pointed_out: shown.pointed_out_block() == Some(index),
        scale_factor: inputs.scale_factor,
    };
    let row = doc_row(markdown_block(
        shown,
        block,
        &inputs.commenting,
        &inputs.outlined,
        cx,
    ));
    let row = match space_after(blocks[index].kind, next) {
        Spacing::WithinList => row.pb_1(),
        Spacing::BetweenBlocks => row.pb_3(),
        Spacing::AfterFrontMatter => row.pb_8(),
        Spacing::EndOfDoc => row.pb_6(),
    };
    row.when(index == 0, |first| first.pt_6())
        .into_any_element()
}

fn doc_row(text: AnyElement) -> Div {
    div()
        .flex_none()
        .w_full()
        .flex()
        .justify_center()
        .child(div().flex_1().min_w_0().max_w(READING_WIDTH).child(text))
}

fn refs_with_unsaved_comments(draft: &DecisionDraft) -> Vec<DocRef> {
    draft
        .annotations()
        .iter()
        .filter(|annotation| !annotation.is_saved())
        .filter_map(|annotation| Some(annotation.anchor.on_doc()?.doc_ref()))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockState {
    ReadOnly,
    Commentable,
    Commenting,
}

fn ref_state(commentable: bool, commenting: &[DocRef], doc_ref: DocRef) -> BlockState {
    match (commentable, commenting.contains(&doc_ref)) {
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
    pointed_out: bool,
    scale_factor: f32,
}

fn recorded_cards(
    shown: &ShownDoc,
    recorded: &[Annotation],
    cx: &App,
) -> Vec<(Option<usize>, (AnnotationId, Excerpt, AnyElement))> {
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
            let (block, location, excerpt) = match anchor {
                Some(anchor) => (
                    Some(anchor.block()),
                    anchor.location(&annotated.doc),
                    excerpt_of(&anchor, shown, cx),
                ),
                None => (None, None, Excerpt::Text(recorded_location(annotation))),
            };
            let id = AnnotationId::Recorded(index);
            let element = recorded_annotation(id, location, &annotation.comment, Frame::Card, cx);
            Some((block, (id, excerpt, element)))
        })
        .collect()
}

fn markdown_block(
    shown: &ShownDoc,
    view: BlockView,
    commenting: &[DocRef],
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
    let draws_images = shown.images_replace_text_at(DocRef::block(index));
    let body_claimed_by_finer_targets = is_table || draws_images;
    let cells_commentable = view.commentable && takes_comments;
    div()
        .id(("block", index))
        .role(role(block))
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
                        queue_window.annotate_ref(DocRef::block(index), window, cx)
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
                block_div.children(content_ref(
                    shown,
                    DocRef::block(index),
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
        .children(ref_outline(
            framed_state(state, body_claimed_by_finer_targets),
            BLOCK_GROUP,
            "commenting-block",
            -OUTLINE_OUTSET,
            cx,
        ))
        .when(view.pointed_out, |block_div| {
            block_div.child(
                ref_frame(-OUTLINE_OUTSET)
                    .id("pointed-out-block")
                    .test_support()
                    .border_2()
                    .border_color(theme.info),
            )
        })
        .into_any_element()
}

fn framed_state(state: BlockState, body_claimed_by_finer_targets: bool) -> BlockState {
    match (state, body_claimed_by_finer_targets) {
        (BlockState::Commentable, true) => BlockState::ReadOnly,
        (state, _) => state,
    }
}

fn ref_outline(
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
            ref_frame(outset)
                .border_color(transparent_black())
                .group_hover(group, |hovered| {
                    hovered
                        .border_color(theme.info)
                        .bg(theme.info.opacity(0.08))
                })
                .into_any_element(),
        ),
        BlockState::Commenting => Some(
            ref_frame(outset)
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
    commenting: &[DocRef],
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
                .when(row > 0, |body| body.border_t_1().border_color(theme.border))
                .children((0..table.width().max(cells.len())).map(|position| {
                    let alignment = table
                        .alignments
                        .get(position)
                        .copied()
                        .unwrap_or(CellAlignment::Start);
                    let heads_its_row = table.heads_its_row(position);
                    let cell_box = div()
                        .id(("table-cell", position))
                        .relative()
                        .map(|cell_box| {
                            if heads_its_row {
                                cell_box
                                    .flex_none()
                                    .w(relative(ROW_HEADING_WIDTH))
                                    .bg(theme.table_head)
                                    .text_color(theme.table_head_foreground)
                            } else {
                                cell_box.flex_1()
                            }
                        })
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
                    let doc_ref = DocRef::cell(index, row, position);
                    let state = ref_state(commentable, commenting, doc_ref);
                    cell_box
                        .role(match (is_header, heads_its_row) {
                            (true, _) => Role::ColumnHeader,
                            (false, true) => Role::RowHeader,
                            (false, false) => Role::Cell,
                        })
                        .test_support()
                        .aria_label(SharedString::from(cell.accessible_name.clone()))
                        .group(CELL_GROUP)
                        .when(state != BlockState::ReadOnly, |cell| {
                            cell.cursor_pointer().on_click(cx.listener(
                                move |queue_window, _: &ClickEvent, window, cx| {
                                    cx.stop_propagation();
                                    queue_window.annotate_ref(doc_ref, window, cx)
                                },
                            ))
                        })
                        .children(content_ref(
                            shown,
                            doc_ref,
                            outlined,
                            alignment,
                            scale_factor,
                            cx,
                        ))
                        .children(ref_outline(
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
                        queue_window.annotate_ref(DocRef::block(block), window, cx)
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

fn ref_frame(outset: Pixels) -> Div {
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
    WithinList,
    BetweenBlocks,
    AfterFrontMatter,
    EndOfDoc,
}

fn space_after(kind: BlockKind, next: Option<BlockKind>) -> Spacing {
    match (kind, next) {
        (_, None) => Spacing::EndOfDoc,
        (BlockKind::ListItem, Some(BlockKind::ListItem)) => Spacing::WithinList,
        (BlockKind::FrontMatter, Some(_)) => Spacing::AfterFrontMatter,
        (_, Some(_)) => Spacing::BetweenBlocks,
    }
}

fn is_ruled_heading(kind: BlockKind) -> bool {
    matches!(kind, BlockKind::Heading { depth: 1 | 2 })
}

fn role(block: &Block) -> Role {
    match block.kind {
        BlockKind::Heading { .. } => Role::Heading,
        BlockKind::Paragraph => Role::Paragraph,
        BlockKind::ListItem => Role::ListItem,
        BlockKind::Code => Role::Code,
        BlockKind::Table => Role::Table,
        BlockKind::Quote => Role::Blockquote,
        BlockKind::Footnote => Role::DocFootnote,
        BlockKind::Rule => Role::Splitter,
        BlockKind::FrontMatter if block.table.is_some() => Role::Table,
        BlockKind::FrontMatter => Role::Code,
        BlockKind::Other => Role::GenericContainer,
    }
}

fn content_ref(
    shown: &ShownDoc,
    doc_ref: DocRef,
    outlined: &OutlinedRegions,
    alignment: CellAlignment,
    scale_factor: f32,
    cx: &Context<QueueWindow>,
) -> Option<AnyElement> {
    let text_view = |text| TextView::new(text).into_any_element();
    let image_row = |images| {
        drawn_image_row(doc_ref, images, outlined, scale_factor, cx).map(|row| match alignment {
            CellAlignment::Start => row,
            CellAlignment::Center => row.justify_center(),
            CellAlignment::End => row.justify_end(),
        })
    };
    Some(match shown.content_at(doc_ref)? {
        ContentRef::Text(text) => text_view(text),
        ContentRef::Images(images) => image_row(images).into_any_element(),
        ContentRef::TextAndImages(text, images) => div()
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
    fn cards_are_listed_by_block_then_as_left_with_unplaced_ones_last() {
        let doc = MarkdownDoc::parse("# A\n\nB\n\nC\n");

        let listed: Vec<_> = CommentsByBlock::of(
            &doc,
            [
                (Some(2), "c"),
                (None, "lost"),
                (Some(1), "b1"),
                (Some(0), "a"),
                (Some(1), "b2"),
            ],
        )
        .into_listed()
        .collect();

        assert_eq!(
            listed,
            [
                (Some(0), "a"),
                (Some(1), "b1"),
                (Some(1), "b2"),
                (Some(2), "c"),
                (None, "lost"),
            ]
        );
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
