use std::ops::Range;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::text::{RangeHighlight, TextViewState};
use gpui_kit::{App, AppContext, Entity, ScrollHandle};

use crate::content::AnnotatedDoc;
use crate::ui::comment_margin::CommentMargin;
use crate::ui::doc_rows::DocRows;
use crate::ui::find_query::FindQuery;
use crate::ui::matches::{FindDirection, Findable, MatchColors, MatchCount, Matches};

pub struct ShownDoc {
    annotated: AnnotatedDoc,
    scroll: ScrollHandle,
    comment_margin: CommentMargin,
    block_texts: Vec<Entity<TextViewState>>,
    matches: Matches<DocMatch>,
}

impl ShownDoc {
    pub fn new(annotated: AnnotatedDoc, cx: &mut App) -> Self {
        let block_texts = annotated
            .doc
            .blocks()
            .iter()
            .map(|block| cx.new(|cx| TextViewState::markdown(&block.rendered, cx)))
            .collect();
        Self {
            annotated,
            scroll: ScrollHandle::new(),
            comment_margin: CommentMargin::default(),
            block_texts,
            matches: Matches::default(),
        }
    }

    pub fn annotated(&self) -> &AnnotatedDoc {
        &self.annotated
    }

    pub fn scroll(&self) -> &ScrollHandle {
        &self.scroll
    }

    pub fn rows(&self) -> DocRows {
        DocRows::leading_blocks_of(&self.scroll)
    }

    pub fn comment_margin(&self) -> &CommentMargin {
        &self.comment_margin
    }

    pub fn block_text(&self, block: usize) -> Option<&Entity<TextViewState>> {
        self.block_texts.get(block)
    }

    fn highlight_matches(&self, cx: &mut App) {
        let colors = MatchColors::of(cx.theme());
        let mut by_block: Vec<Vec<RangeHighlight>> =
            self.block_texts.iter().map(|_| Vec::new()).collect();
        for (index, found) in self.matches.iter().enumerate() {
            if let Some(highlights) = by_block.get_mut(found.block) {
                highlights.push(RangeHighlight::new(
                    found.range.clone(),
                    colors.background(self.matches.is_current(index)),
                ));
            }
        }
        for (block, (text, highlights)) in self.block_texts.iter().zip(by_block).enumerate() {
            text.update(cx, |text, cx| {
                if let Err(error) = text.set_range_highlights(highlights, cx) {
                    tracing::warn!(block, %error, "failed to highlight what was found in a block");
                }
            });
        }
    }

    fn reveal_current_match(&self, cx: &mut App) {
        let Some(current) = self.matches.current() else {
            return;
        };
        let Some(text) = self.block_texts.get(current.block) else {
            return;
        };
        let range = current.range.clone();
        text.update(cx, |text, cx| {
            if let Err(error) = text.reveal_range(range, cx) {
                tracing::warn!(block = current.block, %error, "failed to reveal what was found in a block");
            }
        });
    }
}

struct DocMatch {
    block: usize,
    range: Range<usize>,
}

impl Findable for ShownDoc {
    fn find(&mut self, query: &FindQuery, cx: &mut App) {
        let matches = self
            .block_texts
            .iter()
            .enumerate()
            .flat_map(|(block, text)| {
                let rendered = text.read(cx).rendered_text();
                query
                    .matches_in(rendered.as_str())
                    .into_iter()
                    .map(move |range| DocMatch { block, range })
            })
            .collect();
        self.matches = Matches::new(matches);
        self.highlight_matches(cx);
        self.reveal_current_match(cx);
    }

    fn step(&mut self, direction: FindDirection, cx: &mut App) {
        self.matches.step(direction);
        self.highlight_matches(cx);
        self.reveal_current_match(cx);
    }

    fn clear_matches(&mut self, cx: &mut App) {
        self.matches = Matches::default();
        for text in &self.block_texts {
            text.update(cx, |text, cx| text.clear_range_highlights(cx));
        }
    }

    fn match_count(&self) -> Option<MatchCount> {
        self.matches.count()
    }
}
