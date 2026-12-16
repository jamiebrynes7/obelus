use std::collections::{BTreeSet, HashMap};
use std::ops::Range;
use std::sync::Arc;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::text::{RangeHighlight, RenderedText, TextViewState};
use gpui_kit::{App, AppContext, Entity, ScrollHandle, Subscription};

use crate::content::{AnnotatedDoc, DocImage, DocRef, ImagesRef};
use crate::ui::comments_column::CommentsList;
use crate::ui::doc_rows::DocRows;
use crate::ui::drawn_image::{DrawnImage, ImageLoad};
use crate::ui::excerpt::first_non_blank_line;
use crate::ui::find_query::FindQuery;
use crate::ui::lightbox::{Lightbox, step_from};
use crate::ui::matches::{Findable, MatchColors, MatchCount, Matches};
use crate::ui::step_direction::StepDirection;

pub enum ContentRef<'a> {
    Text(&'a Entity<TextViewState>),
    Images(Vec<DrawnImage<'a>>),
    TextAndImages(&'a Entity<TextViewState>, Vec<DrawnImage<'a>>),
}

pub struct ShownDoc {
    annotated: AnnotatedDoc,
    scroll: ScrollHandle,
    comments_list: CommentsList,
    texts: Vec<(DocRef, Entity<TextViewState>)>,
    text_index: HashMap<DocRef, usize>,
    image_loads: HashMap<Arc<str>, ImageLoad>,
    first_image_in_doc_order: HashMap<DocRef, usize>,
    lightbox: Option<Lightbox>,
    matches: Matches<DocMatch>,
    searched: HashMap<DocRef, RenderedText>,
    refind_on_text_change: Option<Vec<Subscription>>,
    pointed_out: Option<PointedOut>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointedOut {
    block: usize,
    pointing: u64,
}

impl ShownDoc {
    pub fn new(annotated: AnnotatedDoc, cx: &mut App) -> Self {
        let mut texts = Vec::new();
        let mut image_loads = HashMap::new();
        let mut first_image_in_doc_order = HashMap::new();
        let mut images_before = 0;
        for (doc_ref, referenced) in annotated.doc.leaf_refs() {
            let images = referenced.images();
            first_image_in_doc_order.insert(doc_ref, images_before);
            images_before += images.all().len();
            for image in images.all() {
                image_loads.insert(Arc::clone(&image.name), ImageLoad::Loading);
            }
            if !matches!(images, ImagesRef::Standalone(_)) {
                let text = cx.new(|cx| TextViewState::markdown(referenced.rendered(), cx));
                texts.push((doc_ref, text));
            }
        }
        let text_index = texts
            .iter()
            .enumerate()
            .map(|(index, (doc_ref, _))| (*doc_ref, index))
            .collect();
        Self {
            annotated,
            scroll: ScrollHandle::new(),
            comments_list: CommentsList::default(),
            texts,
            text_index,
            image_loads,
            first_image_in_doc_order,
            lightbox: None,
            matches: Matches::default(),
            searched: HashMap::new(),
            refind_on_text_change: None,
            pointed_out: None,
        }
    }

    pub fn images_to_load(&self) -> Vec<Arc<str>> {
        self.image_loads
            .iter()
            .filter(|(_, load)| matches!(load, ImageLoad::Loading))
            .map(|(name, _)| Arc::clone(name))
            .collect()
    }

    pub fn image_loaded(&mut self, name: &str, load: ImageLoad) {
        if let Some(loading) = self.image_loads.get_mut(name) {
            *loading = load;
        }
    }

    pub fn open_lightbox(&mut self, in_doc_order: usize) -> Option<&mut Lightbox> {
        self.lightbox = Some(self.lightbox_of(in_doc_order)?);
        self.lightbox.as_mut()
    }

    fn lightbox_of(&self, in_doc_order: usize) -> Option<Lightbox> {
        let (block, image) = self.annotated.doc.images_in_order().nth(in_doc_order)?;
        let Some(ImageLoad::Loaded(drawn)) = self.image_loads.get(&image.name) else {
            return None;
        };
        let details = *self.annotated.attachments.get(&*image.name)?;
        Some(Lightbox::of(
            block,
            image.clone(),
            in_doc_order,
            Arc::clone(drawn),
            details,
        ))
    }

    pub fn step_lightbox(&mut self, direction: StepDirection) -> bool {
        let Some(open) = &self.lightbox else {
            return false;
        };
        let Some(stepped) = step_from(
            open.in_doc_order(),
            self.annotated.doc.images_in_order().count(),
            direction,
            |in_doc_order| self.lightbox_of(in_doc_order),
        ) else {
            return false;
        };
        self.lightbox = Some(open.stepped_to(stepped));
        true
    }

    pub fn close_lightbox(&mut self) -> Option<Lightbox> {
        self.lightbox.take()
    }

    pub fn lightbox_mut(&mut self) -> Option<&mut Lightbox> {
        self.lightbox.as_mut()
    }

    pub fn lightboxed(&self) -> Option<&Lightbox> {
        self.lightbox.as_ref()
    }

    pub fn images_replace_text_at(&self, doc_ref: DocRef) -> bool {
        self.annotated
            .doc
            .resolve(doc_ref)
            .is_some_and(|referenced| !referenced.images().all().is_empty())
            && !self.text_index.contains_key(&doc_ref)
    }

    pub fn content_at(&self, doc_ref: DocRef) -> Option<ContentRef<'_>> {
        let images = self.annotated.doc.resolve(doc_ref)?.images();
        let first_image = *self.first_image_in_doc_order.get(&doc_ref)?;
        let Some(index) = self.text_index.get(&doc_ref) else {
            return self
                .drawn_images(first_image, images.all())
                .map(ContentRef::Images);
        };
        let (_, text) = self.texts.get(*index)?;
        let drawn: Vec<_> = match images {
            ImagesRef::InText(images) => images
                .iter()
                .enumerate()
                .filter_map(|(position, image)| self.drawn_image(first_image + position, image))
                .collect(),
            ImagesRef::None | ImagesRef::Standalone(_) => Vec::new(),
        };
        Some(if drawn.is_empty() {
            ContentRef::Text(text)
        } else {
            ContentRef::TextAndImages(text, drawn)
        })
    }

    fn drawn_images<'a>(
        &'a self,
        first_image: usize,
        images: &'a [DocImage],
    ) -> Option<Vec<DrawnImage<'a>>> {
        if images.is_empty() {
            return None;
        }
        images
            .iter()
            .enumerate()
            .map(|(position, image)| self.drawn_image(first_image + position, image))
            .collect()
    }

    fn drawn_image<'a>(
        &'a self,
        in_doc_order: usize,
        image: &'a DocImage,
    ) -> Option<DrawnImage<'a>> {
        Some(DrawnImage {
            image,
            in_doc_order,
            details: *self.annotated.attachments.get(&*image.name)?,
            load: self.image_loads.get(&image.name)?,
        })
    }

    pub fn point_out(&mut self, block: usize, pointing: u64) -> PointedOut {
        let pointed_out = PointedOut { block, pointing };
        self.pointed_out = Some(pointed_out);
        pointed_out
    }

    pub fn stop_pointing_out(&mut self, pointed_out: PointedOut) -> bool {
        if self.pointed_out != Some(pointed_out) {
            return false;
        }
        self.pointed_out = None;
        true
    }

    pub fn pointed_out_block(&self) -> Option<usize> {
        self.pointed_out.map(|pointed_out| pointed_out.block)
    }

    pub fn first_rendered_line(&self, doc_ref: DocRef, cx: &App) -> Option<String> {
        let (_, text) = self.texts.get(*self.text_index.get(&doc_ref)?)?;
        first_non_blank_line(text.read(cx).rendered_text().as_str()).map(str::to_owned)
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

    pub fn comments_list(&self) -> &CommentsList {
        &self.comments_list
    }

    pub fn follow_texts_once(
        &mut self,
        mut follow: impl FnMut(DocRef, &Entity<TextViewState>) -> Subscription,
    ) {
        if self.refind_on_text_change.is_none() {
            let followers = self
                .texts
                .iter()
                .map(|(doc_ref, text)| follow(*doc_ref, text))
                .collect();
            self.refind_on_text_change = Some(followers);
        }
    }

    pub fn text_changed_since_searched(&self, doc_ref: DocRef, cx: &App) -> bool {
        let Some(searched) = self.searched.get(&doc_ref) else {
            return false;
        };
        let Some((_, text)) = self
            .text_index
            .get(&doc_ref)
            .and_then(|&index| self.texts.get(index))
        else {
            return false;
        };
        *searched != text.read(cx).rendered_text()
    }

    pub fn find_in_place(&mut self, query: &FindQuery, cx: &mut App) {
        let matches = self.search(query, cx);
        self.matches = self.matches.refound(matches);
        self.highlight_every_text(cx);
    }

    fn search(&mut self, query: &FindQuery, cx: &App) -> Vec<DocMatch> {
        let mut matches = Vec::new();
        self.searched.clear();
        for (index, (doc_ref, text)) in self.texts.iter().enumerate() {
            let rendered = text.read(cx).rendered_text();
            matches.extend(
                query
                    .matches_in(rendered.as_str())
                    .into_iter()
                    .map(|range| DocMatch { text: index, range }),
            );
            self.searched.insert(*doc_ref, rendered);
        }
        matches
    }

    fn highlight_every_text(&self, cx: &mut App) {
        let colors = MatchColors::of(cx.theme());
        let mut by_text: Vec<Vec<RangeHighlight>> = self.texts.iter().map(|_| Vec::new()).collect();
        for (index, found) in self.matches.iter().enumerate() {
            if let Some(highlights) = by_text.get_mut(found.text) {
                highlights.push(self.highlight_of(index, found, colors));
            }
        }
        for (index, highlights) in by_text.into_iter().enumerate() {
            self.set_highlights(index, highlights, cx);
        }
    }

    fn highlight_text(&self, index: usize, cx: &mut App) {
        let colors = MatchColors::of(cx.theme());
        let highlights = self
            .matches
            .iter()
            .enumerate()
            .filter(|(_, found)| found.text == index)
            .map(|(match_index, found)| self.highlight_of(match_index, found, colors))
            .collect::<Vec<_>>();
        self.set_highlights(index, highlights, cx);
    }

    fn highlight_of(&self, index: usize, found: &DocMatch, colors: MatchColors) -> RangeHighlight {
        RangeHighlight::new(
            found.range.clone(),
            colors.background(self.matches.is_current(index)),
        )
    }

    fn set_highlights(&self, index: usize, highlights: Vec<RangeHighlight>, cx: &mut App) {
        let Some((doc_ref, text)) = self.texts.get(index) else {
            return;
        };
        text.update(cx, |text, cx| {
            if let Err(error) = text.set_range_highlights(highlights, cx) {
                tracing::warn!(?doc_ref, %error, "failed to highlight what was found in a block");
            }
        });
    }

    fn reveal_current_match(&self, cx: &mut App) {
        let Some(current) = self.matches.current() else {
            return;
        };
        let Some((doc_ref, text)) = self.texts.get(current.text) else {
            return;
        };
        let range = current.range.clone();
        text.update(cx, |text, cx| {
            if let Err(error) = text.reveal_range(range, cx) {
                tracing::warn!(?doc_ref, %error, "failed to reveal what was found in a block");
            }
        });
    }
}

#[derive(PartialEq, Eq)]
struct DocMatch {
    text: usize,
    range: Range<usize>,
}

impl Findable for ShownDoc {
    fn find(&mut self, query: &FindQuery, cx: &mut App) {
        let matches = self.search(query, cx);
        self.matches = Matches::new(matches);
        self.highlight_every_text(cx);
        self.reveal_current_match(cx);
    }

    fn step(&mut self, direction: StepDirection, cx: &mut App) {
        if let Some(stepped) = self.matches.step(direction) {
            let texts = stepped
                .touched()
                .filter_map(|index| self.matches.get(index).map(|found| found.text))
                .collect::<BTreeSet<_>>();
            for index in texts {
                self.highlight_text(index, cx);
            }
        }
        self.reveal_current_match(cx);
    }

    fn clear_matches(&mut self, cx: &mut App) {
        self.matches = Matches::default();
        self.searched.clear();
        for (_, text) in &self.texts {
            text.update(cx, |text, cx| text.clear_range_highlights(cx));
        }
    }

    fn recolor(&mut self, cx: &mut App) {
        self.highlight_every_text(cx);
    }

    fn match_count(&self) -> Option<MatchCount> {
        self.matches.count()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::path::PathBuf;
    use std::rc::Rc;

    use gpui_kit::TestAppContext;

    use super::*;
    use crate::content::MarkdownDoc;
    use crate::ui::find_query::MatchCase;

    fn shown(source: &str, cx: &mut App) -> ShownDoc {
        ShownDoc::new(
            AnnotatedDoc {
                path: PathBuf::from("doc.md"),
                doc: MarkdownDoc::parse(source),
                attachments: HashMap::new(),
            },
            cx,
        )
    }

    fn found(source: &str, query: &str, cx: &mut TestAppContext) -> ShownDoc {
        cx.update(gpui_kit::init);
        cx.update(obelus_diff::init);
        let mut doc = cx.update(|cx| shown(source, cx));
        cx.run_until_parked();
        cx.update(|cx| doc.find(&FindQuery::new(query, MatchCase::Ignore), cx));
        cx.run_until_parked();
        doc
    }

    fn notifications_of_each_text(
        doc: &ShownDoc,
        cx: &mut App,
    ) -> Vec<(Rc<Cell<usize>>, Subscription)> {
        doc.texts
            .iter()
            .map(|(_, text)| {
                let notified = Rc::new(Cell::new(0));
                let counts = Rc::clone(&notified);
                let subscription = cx.observe(text, move |_, _| counts.set(counts.get() + 1));
                (notified, subscription)
            })
            .collect()
    }

    #[gpui_kit::test]
    fn a_step_restyles_only_the_texts_holding_the_matches_it_moved_between(
        cx: &mut TestAppContext,
    ) {
        let mut doc = found("alpha\n\nalpha\n\nalpha\n", "alpha", cx);
        let notified = cx.update(|cx| notifications_of_each_text(&doc, cx));

        cx.update(|cx| doc.step(StepDirection::Next, cx));
        cx.run_until_parked();

        let counts: Vec<_> = notified.iter().map(|(count, _)| count.get() > 0).collect();
        assert_eq!(counts, [true, true, false]);
    }

    #[gpui_kit::test]
    fn a_text_changed_after_its_search_is_reported_and_no_other(cx: &mut TestAppContext) {
        let doc = found("alpha\n\nbeta\n", "gamma", cx);
        let (first_ref, _) = doc.texts[0].clone();
        let (second_ref, second) = doc.texts[1].clone();

        second.update(cx, |text, cx| text.set_text("gamma", cx));
        cx.run_until_parked();

        cx.update(|cx| {
            assert!(!doc.text_changed_since_searched(first_ref, cx));
            assert!(doc.text_changed_since_searched(second_ref, cx));
        });
    }

    #[gpui_kit::test]
    fn recoloring_highlights_every_text_holding_a_match_again(cx: &mut TestAppContext) {
        let mut doc = found("alpha\n\nbeta\n\nalpha\n", "alpha", cx);
        let notified = cx.update(|cx| notifications_of_each_text(&doc, cx));

        cx.update(|cx| doc.recolor(cx));
        cx.run_until_parked();

        assert!(notified[0].0.get() > 0);
        assert!(notified[2].0.get() > 0);
    }

    #[gpui_kit::test]
    fn finding_in_place_keeps_the_current_match_and_does_not_reveal_it(cx: &mut TestAppContext) {
        let mut doc = found("alpha\n\nalpha\n\nalpha\n", "alpha", cx);
        cx.update(|cx| doc.step(StepDirection::Next, cx));
        let (_, first) = doc.texts[0].clone();
        first.update(cx, |text, cx| text.set_text("beta", cx));
        cx.run_until_parked();
        let notified = cx.update(|cx| notifications_of_each_text(&doc, cx));

        cx.update(|cx| doc.find_in_place(&FindQuery::new("alpha", MatchCase::Ignore), cx));
        cx.run_until_parked();

        assert_eq!(
            doc.match_count(),
            Some(MatchCount {
                current: 0,
                total: 2
            })
        );
        assert_eq!(doc.matches.current().map(|found| found.text), Some(1));
        assert!(notified[1].0.get() > 0);
    }

    #[gpui_kit::test]
    fn nothing_is_reported_changed_once_find_is_cleared(cx: &mut TestAppContext) {
        let mut doc = found("alpha\n", "alpha", cx);
        cx.update(|cx| doc.clear_matches(cx));
        let (first_ref, first) = doc.texts[0].clone();

        first.update(cx, |text, cx| text.set_text("beta", cx));
        cx.run_until_parked();

        cx.update(|cx| assert!(!doc.text_changed_since_searched(first_ref, cx)));
    }
}
