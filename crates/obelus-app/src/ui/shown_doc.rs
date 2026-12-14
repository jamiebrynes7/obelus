use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::text::{RangeHighlight, TextViewState};
use gpui_kit::{App, AppContext, Entity, ScrollHandle};

use crate::content::{AnnotatedDoc, DocImage, ImagesRef};
use crate::ui::annotation::DocRef;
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
        let mut show = |doc_ref: DocRef, rendered: &str, images: &ImagesRef, cx: &mut App| {
            first_image_in_doc_order.insert(doc_ref, images_before);
            images_before += images.all().len();
            for image in images.all() {
                image_loads.insert(Arc::clone(&image.name), ImageLoad::Loading);
            }
            if !matches!(images, ImagesRef::Standalone(_)) {
                let text = cx.new(|cx| TextViewState::markdown(rendered, cx));
                texts.push((doc_ref, text));
            }
        };
        for (index, block) in annotated.doc.blocks().iter().enumerate() {
            let Some(table) = &block.table else {
                show(DocRef::block(index), &block.rendered, &block.images, cx);
                continue;
            };
            for (row, cells) in table.rows.iter().enumerate() {
                for (position, cell) in cells.iter().enumerate() {
                    show(
                        DocRef::cell(index, row, position),
                        &cell.rendered,
                        &cell.images,
                        cx,
                    );
                }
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

    pub fn images_replace_text_at(&self, doc_ref: DocRef, images: &ImagesRef) -> bool {
        !images.all().is_empty() && !self.text_index.contains_key(&doc_ref)
    }

    pub fn content_at<'a>(
        &'a self,
        doc_ref: DocRef,
        images: &'a ImagesRef,
    ) -> Option<ContentRef<'a>> {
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
        for ((doc_ref, text), highlights) in self.texts.iter().zip(by_text) {
            text.update(cx, |text, cx| {
                if let Err(error) = text.set_range_highlights(highlights, cx) {
                    tracing::warn!(?doc_ref, %error, "failed to highlight what was found in a block");
                }
            });
        }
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

    fn step(&mut self, direction: StepDirection, cx: &mut App) {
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
