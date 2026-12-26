use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::resizable::{HandleEdge, resize_handle};
use gpui_kit::component::{ActiveTheme, Icon, Sizable};
use gpui_kit::{
    AnyElement, App, Axis, ClickEvent, Context, DragMoveEvent, Empty, IntoElement, ParentElement,
    Pixels, Render, Role, ScrollHandle, SharedString, Styled, TestSupportExt, Window, div,
    prelude::*, px, transparent_black,
};

use crate::ui::QueueWindow;
use crate::ui::annotation_id::AnnotationId;
use crate::ui::column::column_header;
use crate::ui::excerpt::Excerpt;

const LOCATED_FRAME_INSET: Pixels = px(5.);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CommentsWidth(Pixels);

impl CommentsWidth {
    pub const NARROWEST: Self = Self(px(240.));
    pub const WIDEST: Self = Self(px(480.));

    pub fn clamped(width: Pixels) -> Self {
        Self(width.clamp(Self::NARROWEST.0, Self::WIDEST.0))
    }

    pub fn pixels(self) -> Pixels {
        self.0
    }
}

impl Default for CommentsWidth {
    fn default() -> Self {
        Self(px(320.))
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct CommentsColumn {
    hidden: bool,
    width: CommentsWidth,
}

impl CommentsColumn {
    pub fn is_hidden(self) -> bool {
        self.hidden
    }

    pub fn width(self) -> CommentsWidth {
        self.width
    }

    pub fn show(&mut self) {
        self.hidden = false;
    }

    pub fn toggle(&mut self) {
        self.hidden = !self.hidden;
    }

    pub fn set_width(&mut self, width: CommentsWidth) {
        self.width = width;
    }

    pub fn for_opened_session(self, commented: bool) -> Self {
        Self {
            hidden: !commented,
            ..self
        }
    }
}

#[derive(Clone, Default)]
pub struct CommentsList(Rc<RefCell<ListState>>);

#[derive(Default)]
struct ListState {
    scroll: ScrollHandle,
    revealing: Option<Revealing>,
    located: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
enum Revealing {
    Card(AnnotationId),
    FirstOnBlock(usize),
}

pub struct ListedCard {
    pub block: Option<usize>,
    pub id: AnnotationId,
    pub excerpt: Excerpt,
    pub element: AnyElement,
}

impl CommentsList {
    pub fn render(
        &self,
        column: CommentsColumn,
        listed: Vec<ListedCard>,
        empty_hint: EmptyHint,
        cx: &Context<QueueWindow>,
    ) -> AnyElement {
        let theme = cx.theme();
        let heading = SharedString::from(comments_heading(listed.len()));
        if column.is_hidden() {
            return hidden_column(heading, listed.len(), cx);
        }
        self.scroll_to_revealed(&listed);
        let body = if listed.is_empty() {
            no_comments(empty_hint, cx)
        } else {
            let located =
                |card: &ListedCard| card.block.is_some_and(|block| self.is_located(block));
            div()
                .id("comments-list")
                .test_support()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.scroll())
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .children(listed.into_iter().map(|card| {
                    let located = located(&card);
                    listed_card(card, located, cx)
                }))
                .into_any_element()
        };
        div()
            .id("comments-column")
            .test_support()
            .aria_label(heading.clone())
            .relative()
            .w(column.width().pixels())
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .border_l_1()
            .border_color(theme.border)
            .on_drag_move(
                cx.listener(|this, event: &DragMoveEvent<CommentsEdgeDrag>, _, cx| {
                    let width = event.bounds.right() - event.event.position.x;
                    this.resize_comments(CommentsWidth::clamped(width), cx);
                }),
            )
            .child(column_header(
                heading,
                None,
                comments_toggle(
                    "hide-comments",
                    IconName::ChevronsRight,
                    "Hide comments",
                    cx,
                ),
                cx,
            ))
            .child(body)
            .child(
                resize_handle("comments-edge", Axis::Horizontal)
                    .inside(HandleEdge::Leading)
                    .on_drag(CommentsEdgeDrag, |drag, _, _, cx| cx.new(|_| drag.clone())),
            )
            .into_any_element()
    }

    pub fn reveal(&self, card: AnnotationId) {
        self.0.borrow_mut().revealing = Some(Revealing::Card(card));
    }

    pub fn toggle_located(&self, block: usize) {
        if self.is_located(block) {
            self.0.borrow_mut().located = None;
            return;
        }
        self.locate(block);
    }

    pub fn locate(&self, block: usize) {
        let mut state = self.0.borrow_mut();
        state.located = Some(block);
        state.revealing = Some(Revealing::FirstOnBlock(block));
    }

    pub fn is_located(&self, block: usize) -> bool {
        self.0.borrow().located == Some(block)
    }

    pub fn forget_all_but(&self, commented: &[usize]) {
        let mut state = self.0.borrow_mut();
        if state
            .located
            .is_some_and(|block| !commented.contains(&block))
        {
            state.located = None;
        }
    }

    fn scroll(&self) -> ScrollHandle {
        self.0.borrow().scroll.clone()
    }

    fn scroll_to_revealed(&self, listed: &[ListedCard]) {
        let mut state = self.0.borrow_mut();
        let Some(revealing) = state.revealing.take() else {
            return;
        };
        if let Some(index) = revealed_index(&revealing, listed) {
            state.scroll.scroll_to_item(index);
        }
    }
}

fn revealed_index(revealing: &Revealing, listed: &[ListedCard]) -> Option<usize> {
    listed.iter().position(|listed| match revealing {
        Revealing::Card(card) => listed.id == *card,
        Revealing::FirstOnBlock(block) => listed.block == Some(*block),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyHint {
    ClickToComment,
    NoComments,
}

impl EmptyHint {
    fn text(self) -> &'static str {
        match self {
            Self::ClickToComment => "Click a block to comment",
            Self::NoComments => "No comments",
        }
    }
}

#[derive(Clone)]
struct CommentsEdgeDrag;

impl Render for CommentsEdgeDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

fn hidden_column(heading: SharedString, count: usize, cx: &Context<QueueWindow>) -> AnyElement {
    let theme = cx.theme();
    div()
        .id("comments-column")
        .test_support()
        .aria_label(heading)
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .p_1()
        .border_l_1()
        .border_color(theme.border)
        .child(comments_toggle(
            "show-comments",
            IconName::MessageSquareText,
            "Show comments",
            cx,
        ))
        .when(count > 0, |strip| {
            strip.child(
                div()
                    .id("comments-count")
                    .test_support()
                    .aria_label(SharedString::from(count.to_string()))
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(count.to_string()),
            )
        })
        .into_any_element()
}

fn comments_toggle(
    id: &'static str,
    icon: IconName,
    action: &'static str,
    cx: &Context<QueueWindow>,
) -> Button {
    Button::new(id)
        .small()
        .ghost()
        .icon(Icon::new(icon))
        .tooltip(action)
        .accessibility_label(action)
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_comments(cx)))
}

fn comments_heading(count: usize) -> String {
    format!("Comments · {count}")
}

fn listed_card(card: ListedCard, located: bool, cx: &Context<QueueWindow>) -> AnyElement {
    let theme = cx.theme();
    let excerpt = excerpt_line(card.block, card.excerpt, cx);
    div()
        .id(card.id.listed())
        .test_support()
        .flex_none()
        .rounded_md()
        .border_1()
        .border_color(transparent_black())
        .p(LOCATED_FRAME_INSET - px(1.))
        .when(located, |frame| {
            frame
                .aria_label("Located")
                .border_color(theme.info)
                .bg(theme.info.opacity(0.08))
        })
        .flex()
        .flex_col()
        .gap_1p5()
        .child(excerpt)
        .child(card.element)
        .into_any_element()
}

fn excerpt_line(block: Option<usize>, excerpt: Excerpt, cx: &Context<QueueWindow>) -> AnyElement {
    let theme = cx.theme();
    let (icon, text) = match excerpt {
        Excerpt::Text(text) => (None, text),
        Excerpt::Image(text) => (Some(Icon::new(IconName::Image).xsmall()), text),
    };
    div()
        .id("comment-excerpt")
        .test_support()
        .aria_label(text.clone())
        .flex()
        .items_center()
        .gap_1()
        .min_w_0()
        .text_xs()
        .text_color(theme.muted_foreground)
        .children(icon)
        .child(div().min_w_0().truncate().child(text))
        .when_some(block, |line, block| {
            line.role(Role::Button)
                .cursor_pointer()
                .hover(|line| line.text_color(theme.foreground))
                .on_click(cx.listener(move |queue_window, _: &ClickEvent, _, cx| {
                    queue_window.point_out_block(block, cx)
                }))
        })
        .into_any_element()
}

fn no_comments(hint: EmptyHint, cx: &App) -> AnyElement {
    let text = hint.text();
    div()
        .id("no-comments")
        .test_support()
        .aria_label(text)
        .p_3()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(text)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(block: Option<usize>, id: usize) -> ListedCard {
        ListedCard {
            block,
            id: AnnotationId::Drafted(id),
            excerpt: Excerpt::Text("excerpt".into()),
            element: Empty.into_any_element(),
        }
    }

    #[test]
    fn a_width_outside_the_bounds_is_clamped_to_the_nearest_bound() {
        assert_eq!(CommentsWidth::clamped(px(300.)).pixels(), px(300.));
        assert_eq!(CommentsWidth::clamped(px(100.)), CommentsWidth::NARROWEST);
        assert_eq!(CommentsWidth::clamped(px(900.)), CommentsWidth::WIDEST);
        assert_eq!(CommentsWidth::default().pixels(), px(320.));
    }

    #[test]
    fn opening_a_session_shows_the_column_only_if_the_doc_has_comments() {
        let widened = CommentsColumn {
            hidden: false,
            width: CommentsWidth::WIDEST,
        };

        assert_eq!(
            widened.for_opened_session(false),
            CommentsColumn {
                hidden: true,
                width: CommentsWidth::WIDEST,
            }
        );
        assert_eq!(
            CommentsColumn {
                hidden: true,
                width: CommentsWidth::WIDEST,
            }
            .for_opened_session(true),
            widened
        );
    }

    #[test]
    fn the_heading_counts_the_cards_listed() {
        assert_eq!(comments_heading(3), "Comments · 3");
    }

    #[test]
    fn a_card_is_revealed_where_it_is_listed() {
        let comments = [listed(Some(0), 4), listed(Some(2), 1), listed(None, 7)];

        assert_eq!(
            revealed_index(&Revealing::Card(AnnotationId::Drafted(1)), &comments),
            Some(1)
        );
        assert_eq!(
            revealed_index(&Revealing::Card(AnnotationId::Drafted(9)), &comments),
            None
        );
    }

    #[test]
    fn locating_a_block_reveals_its_first_card() {
        let comments = [listed(Some(0), 0), listed(Some(2), 1), listed(Some(2), 2)];

        assert_eq!(
            revealed_index(&Revealing::FirstOnBlock(2), &comments),
            Some(1)
        );
    }

    #[test]
    fn located_comments_are_forgotten_once_their_block_has_none() {
        let list = CommentsList::default();
        list.toggle_located(3);

        list.forget_all_but(&[1]);

        assert!(!list.is_located(3));
    }

    #[test]
    fn locating_the_located_block_again_clears_it() {
        let list = CommentsList::default();
        list.toggle_located(3);
        assert!(list.is_located(3));

        list.toggle_located(3);

        assert!(!list.is_located(3));
    }

    #[test]
    fn locating_the_located_block_keeps_it_located_and_reveals_it_again() {
        let list = CommentsList::default();
        list.locate(3);

        list.locate(3);

        assert!(list.is_located(3));
        assert_eq!(list.0.borrow().revealing, Some(Revealing::FirstOnBlock(3)));
    }
}
