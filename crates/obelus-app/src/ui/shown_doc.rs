use std::collections::HashMap;
use std::ops::Range;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::text::{RangeHighlight, TextViewState};
use gpui_kit::{App, AppContext, Entity, ScrollHandle};

use crate::content::AnnotatedDoc;
use crate::ui::annotation::DocSpot;
use crate::ui::comment_margin::CommentMargin;
use crate::ui::doc_rows::DocRows;
use crate::ui::find_query::FindQuery;
use crate::ui::matches::{FindDirection, Findable, MatchColors, MatchCount, Matches};

pub struct ShownDoc {
    annotated: AnnotatedDoc,
    scroll: ScrollHandle,
    comment_margin: CommentMargin,
    texts: Vec<(DocSpot, Entity<TextViewState>)>,
    text_index: HashMap<DocSpot, usize>,
    matches: Matches<DocMatch>,
}

impl ShownDoc {
    pub fn new(annotated: AnnotatedDoc, cx: &mut App) -> Self {
        let mut texts = Vec::new();
        for (index, block) in annotated.doc.blocks().iter().enumerate() {
            let Some(table) = &block.table else {
                let text = cx.new(|cx| TextViewState::markdown(&block.rendered, cx));
                texts.push((DocSpot::block(index), text));
                continue;
            };
            for (row, cells) in table.rows.iter().enumerate() {
                for (position, cell) in cells.iter().enumerate() {
                    let text = cx.new(|cx| TextViewState::markdown(&cell.rendered, cx));
                    texts.push((DocSpot::cell(index, row, position), text));
                }
            }
        }
        let text_index = texts
            .iter()
            .enumerate()
            .map(|(index, (spot, _))| (*spot, index))
            .collect();
        Self {
            annotated,
            scroll: ScrollHandle::new(),
            comment_margin: CommentMargin::default(),
            texts,
            text_index,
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

    pub fn text_at(&self, spot: DocSpot) -> Option<&Entity<TextViewState>> {
        let index = self.text_index.get(&spot)?;
        self.texts.get(*index).map(|(_, text)| text)
    }

    fn highlight_matches(&self, cx: &mut App) {
        let colors = MatchColors::of(cx.theme());
        let mut by_text: Vec<Vec<RangeHighlight>> = self.texts.iter().map(|_| Vec::new()).collect();
        for (index, found) in self.matches.iter().enumerate() {
            if let Some(highlights) = by_text.get_mut(found.text) {
                highlights.push(RangeHighlight::new(
                    found.range.clone(),
                    colors.background(self.matches.is_current(index)),
                ));
            }
        }
        for ((spot, text), highlights) in self.texts.iter().zip(by_text) {
            text.update(cx, |text, cx| {
                if let Err(error) = text.set_range_highlights(highlights, cx) {
                    tracing::warn!(?spot, %error, "failed to highlight what was found in a block");
                }
            });
        }
    }

    fn reveal_current_match(&self, cx: &mut App) {
        let Some(current) = self.matches.current() else {
            return;
        };
        let Some((spot, text)) = self.texts.get(current.text) else {
            return;
        };
        let range = current.range.clone();
        text.update(cx, |text, cx| {
            if let Err(error) = text.reveal_range(range, cx) {
                tracing::warn!(?spot, %error, "failed to reveal what was found in a block");
            }
        });
    }
}

struct DocMatch {
    text: usize,
    range: Range<usize>,
}

impl Findable for ShownDoc {
    fn find(&mut self, query: &FindQuery, cx: &mut App) {
        let matches = self
            .texts
            .iter()
            .enumerate()
            .flat_map(|(index, (_, text))| {
                let rendered = text.read(cx).rendered_text();
                query
                    .matches_in(rendered.as_str())
                    .into_iter()
                    .map(move |range| DocMatch { text: index, range })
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
        for (_, text) in &self.texts {
            text.update(cx, |text, cx| text.clear_range_highlights(cx));
        }
    }

    fn match_count(&self) -> Option<MatchCount> {
        self.matches.count()
    }
}
