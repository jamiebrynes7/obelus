use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Icon, Selectable, Sizable, ThemeStyled};
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Context, CursorStyle, ElementId, FocusHandle, Image,
    ImageSource, InteractiveElement, IntoElement, KeyBinding, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, Role, SharedString, Styled,
    TestSupportExt, actions, canvas, div, img, point, prelude::*, px, size,
};
use obelus_protocol::{AttachmentDetails, PixelRegion};

use crate::content::{AnnotatedDoc, DocImage};
use crate::ui::QueueWindow;
use crate::ui::annotation::{AnnotationDraft, DocAnchor};
use crate::ui::annotation_card::AnnotationCard;
use crate::ui::annotation_id::AnnotationId;
use crate::ui::content::OpenDecision;
use crate::ui::finished_annotation::{Frame, finished_annotation};
use crate::ui::image_regions::{
    RecordedRegion, fractions_of, pixel_region_of, region_on, region_outline,
};
use crate::ui::image_zoom::ZoomedView;
use crate::ui::step_direction::StepDirection;
use crate::ui::window::QUEUE_WINDOW_CONTEXT;

actions!(lightbox, [CloseLightbox, PreviousImage, NextImage]);

const ZOOM_STEP: f32 = 2.;
const CLICK_SLOP: Pixels = px(4.);
const REGION_CARD_WIDTH: Pixels = px(280.);
const REGION_CARD_GAP: Pixels = px(12.);
const REGION_CARD_UNMEASURED_HEIGHT: Pixels = px(160.);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", CloseLightbox, Some(QUEUE_WINDOW_CONTEXT)),
        KeyBinding::new("left", PreviousImage, Some(QUEUE_WINDOW_CONTEXT)),
        KeyBinding::new("right", NextImage, Some(QUEUE_WINDOW_CONTEXT)),
    ]);
}

pub fn step_from<T>(
    from: usize,
    count: usize,
    direction: StepDirection,
    open: impl FnMut(usize) -> Option<T>,
) -> Option<T> {
    match direction {
        StepDirection::Previous => (0..from).rev().find_map(open),
        StepDirection::Next => (from + 1..count).find_map(open),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightboxTool {
    Zoom,
    Pan,
    Region,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightboxMode {
    Commenting,
    Reading,
}

impl LightboxMode {
    pub fn of(decision: Option<&OpenDecision>) -> Self {
        match decision {
            Some(OpenDecision::Drafting(draft)) if draft.is_editable() => Self::Commenting,
            Some(OpenDecision::Drafting(_) | OpenDecision::Decided(_)) | None => Self::Reading,
        }
    }

    fn tools(self) -> &'static [LightboxTool] {
        match self {
            Self::Commenting => &[LightboxTool::Zoom, LightboxTool::Pan, LightboxTool::Region],
            Self::Reading => &[LightboxTool::Zoom, LightboxTool::Pan],
        }
    }

    fn first_tool(self) -> LightboxTool {
        match self {
            Self::Commenting => LightboxTool::Region,
            Self::Reading => LightboxTool::Pan,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OffStage {
    Hide,
    KeepOnStage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    OnImage,
    OutsideImage,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Release {
    Nothing,
    Drew(PixelRegion),
    Clicked(Point<f32>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct RegionDrag {
    from: Point<f32>,
    to: Point<f32>,
}

pub struct Lightbox {
    block: usize,
    image: DocImage,
    in_doc_order: usize,
    drawn: Arc<Image>,
    details: AttachmentDetails,
    returns_focus_to: Option<FocusHandle>,
    chosen_tool: Option<LightboxTool>,
    view: ZoomedView,
    stage: Rc<Cell<Option<Bounds<Pixels>>>>,
    measured_card_heights: Rc<RefCell<HashMap<ElementId, Pixels>>>,
    panning_from: Option<Point<Pixels>>,
    drawing: Option<RegionDrag>,
    pointer: Option<Point<Pixels>>,
}

impl Lightbox {
    pub fn render(
        &self,
        decision: Option<&OpenDecision>,
        annotated: &AnnotatedDoc,
        cx: &Context<QueueWindow>,
    ) -> AnyElement {
        let theme = cx.theme();
        let alt = SharedString::from(self.image.alt.clone());
        let stage_bounds = Rc::clone(&self.stage);
        let regions = shown_regions(self, decision, annotated);
        let under_pointer =
            self.recorded_under_pointer(regions.iter().filter_map(|shown| match &shown.comment {
                RegionComment::Recorded(recorded) => Some(recorded),
                RegionComment::Drafted(_) => None,
            }));
        let mode = LightboxMode::of(decision);
        let editable = mode == LightboxMode::Commenting;
        let outlines = regions
            .iter()
            .enumerate()
            .map(|(position, shown)| {
                let outline = region_outline(self.fractions_of(shown.region), cx)
                    .id(("image-region", position))
                    .test_support();
                outline.into_any_element()
            })
            .chain(self.drawing_fractions(mode).map(|drawing| {
                region_outline(drawing, cx)
                    .id("region-being-drawn")
                    .test_support()
                    .border_dashed()
                    .into_any_element()
            }))
            .collect::<Vec<_>>();
        let drawn = self.stage.get().map(|stage| {
            let image_bounds = self.image_bounds(stage);
            div()
                .id("lightbox-zoomed")
                .test_support()
                .absolute()
                .left(image_bounds.origin.x - stage.origin.x)
                .top(image_bounds.origin.y - stage.origin.y)
                .w(image_bounds.size.width)
                .h(image_bounds.size.height)
                .child(img(ImageSource::Image(Arc::clone(&self.drawn))).size_full())
                .children(outlines)
        });
        let cards = self.stage.get().map(|stage| {
            let image_bounds = self.image_bounds(stage);
            let outlined = regions
                .iter()
                .map(|shown| within(image_bounds, self.fractions_of(shown.region)))
                .collect::<Vec<_>>();
            regions
                .iter()
                .zip(&outlined)
                .filter_map(|(shown, region)| {
                    let card = match &shown.comment {
                        RegionComment::Drafted(annotation) => RegionCard {
                            id: annotation.id.into(),
                            off_stage: if annotation.is_saved() {
                                OffStage::Hide
                            } else {
                                OffStage::KeepOnStage
                            },
                            content: AnnotationCard::of(annotation, None, cx).render(
                                editable,
                                Frame::Host,
                                cx,
                            ),
                        },
                        RegionComment::Recorded(recorded) => {
                            if under_pointer != Some(recorded.index) {
                                return None;
                            }
                            RegionCard {
                                id: AnnotationId::Recorded(recorded.index).child("region"),
                                off_stage: OffStage::Hide,
                                content: finished_annotation(
                                    AnnotationId::Recorded(recorded.index),
                                    None,
                                    recorded.comment,
                                    None,
                                    Frame::Host,
                                    cx,
                                ),
                            }
                        }
                    };
                    let placed = CardPlacement {
                        region: *region,
                        stage,
                        outlined: &outlined,
                    };
                    region_card(self, card, placed, cx)
                })
                .collect::<Vec<_>>()
        });
        let stage = div()
            .id("lightbox-stage")
            .role(Role::Image)
            .test_support()
            .aria_label(alt.clone())
            .relative()
            .size_full()
            .cursor(cursor_for(self, mode))
            .children(drawn)
            .children(cards.into_iter().flatten())
            .child(
                canvas(
                    move |bounds, window, _| {
                        if stage_bounds.replace(Some(bounds)) != Some(bounds) {
                            window.on_next_frame(|window, _| window.refresh());
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            );
        let viewport = div()
            .id("lightbox-viewport")
            .test_support()
            .flex_1()
            .min_h_0()
            .w_full()
            .p_6()
            .overflow_hidden()
            .bg(theme.muted)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|queue_window, event: &MouseDownEvent, window, cx| {
                    queue_window.press_in_lightbox(event.position, event.modifiers.alt, window, cx)
                }),
            )
            .on_mouse_move(cx.listener(|queue_window, event: &MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    queue_window.drag_in_lightbox(event.position, cx);
                } else {
                    queue_window.point_in_lightbox(Some(event.position), cx);
                }
            }))
            .on_hover(cx.listener(|queue_window, hovered: &bool, _, cx| {
                if !hovered {
                    queue_window.point_in_lightbox(None, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|queue_window, _: &MouseUpEvent, window, cx| {
                    queue_window.release_in_lightbox(window, cx)
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|queue_window, _: &MouseUpEvent, window, cx| {
                    queue_window.release_in_lightbox(window, cx)
                }),
            )
            .child(stage);
        div()
            .id("lightbox")
            .role(Role::Dialog)
            .test_support()
            .aria_label(alt.clone())
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .flex_col()
            .bg(theme.background)
            .child(top_bar(self, mode, alt, cx))
            .child(viewport)
            .into_any_element()
    }

    pub fn of(
        block: usize,
        image: DocImage,
        in_doc_order: usize,
        drawn: Arc<Image>,
        details: AttachmentDetails,
    ) -> Self {
        Self {
            block,
            image,
            in_doc_order,
            drawn,
            details,
            returns_focus_to: None,
            chosen_tool: None,
            view: ZoomedView::default(),
            stage: Rc::default(),
            measured_card_heights: Rc::default(),
            panning_from: None,
            drawing: None,
            pointer: None,
        }
    }

    pub fn block(&self) -> usize {
        self.block
    }

    pub fn image(&self) -> &DocImage {
        &self.image
    }

    pub fn in_doc_order(&self) -> usize {
        self.in_doc_order
    }

    pub fn region_of(&self, anchor: &DocAnchor) -> Option<PixelRegion> {
        region_on(
            anchor.block(),
            anchor.image_region()?,
            self.block,
            &self.image.name,
        )
    }

    fn aspect_ratio(&self) -> f32 {
        let AttachmentDetails::Image { width, height } = self.details;
        width.get() as f32 / height.get() as f32
    }

    pub fn stepped_to(&self, mut stepped: Lightbox) -> Lightbox {
        stepped.returns_focus_to = self.returns_focus_to.clone();
        stepped.pointer = self.pointer;
        stepped
    }

    pub fn return_focus_to(&mut self, focused: Option<FocusHandle>) {
        self.returns_focus_to = focused;
    }

    pub fn returns_focus_to(&self) -> Option<&FocusHandle> {
        self.returns_focus_to.as_ref()
    }

    pub fn point_at(&mut self, pointer: Option<Point<Pixels>>) {
        self.pointer = pointer;
    }

    pub fn recorded_under_pointer<'a>(
        &self,
        recorded: impl IntoIterator<Item = &'a RecordedRegion<'a>>,
    ) -> Option<usize> {
        let (pointer, stage) = (self.pointer?, self.stage.get()?);
        let image = self.image_bounds(stage);
        recorded
            .into_iter()
            .filter_map(|recorded| {
                let fractions = self.fractions_of(self.region_of(&recorded.anchor)?);
                within(image, fractions)
                    .contains(&pointer)
                    .then_some((recorded.index, fractions.size.width * fractions.size.height))
            })
            .min_by(|(_, one), (_, other)| one.total_cmp(other))
            .map(|(index, _)| index)
    }

    fn tool(&self, mode: LightboxMode) -> LightboxTool {
        self.chosen_tool
            .filter(|chosen| mode.tools().contains(chosen))
            .unwrap_or_else(|| mode.first_tool())
    }

    pub fn choose(&mut self, tool: LightboxTool, mode: LightboxMode) {
        if !mode.tools().contains(&tool) {
            return;
        }
        self.chosen_tool = Some(tool);
        self.panning_from = None;
        self.drawing = None;
    }

    pub fn press(
        &mut self,
        position: Point<Pixels>,
        zooming_out: bool,
        mode: LightboxMode,
    ) -> Press {
        self.pointer = Some(position);
        let Some(stage) = self.stage.get() else {
            return Press::OutsideImage;
        };
        if !self.image_bounds(stage).contains(&position) {
            return Press::OutsideImage;
        }
        let fitted = contained(stage, self.aspect_ratio());
        match self.tool(mode) {
            LightboxTool::Zoom => {
                let factor = if zooming_out {
                    ZOOM_STEP.recip()
                } else {
                    ZOOM_STEP
                };
                self.view.zoom_at(fraction_of(fitted, position), factor);
            }
            LightboxTool::Pan => self.panning_from = Some(position),
            LightboxTool::Region => {
                let at = image_fraction_at(self.image_bounds(stage), position);
                self.drawing = Some(RegionDrag { from: at, to: at });
            }
        }
        Press::OnImage
    }

    pub fn drag_to(&mut self, position: Point<Pixels>, mode: LightboxMode) -> bool {
        self.pointer = Some(position);
        let Some(stage) = self.stage.get() else {
            return false;
        };
        let at = image_fraction_at(self.image_bounds(stage), position);
        if let Some(drawing) = self.drawing.as_mut() {
            drawing.to = at;
        }
        if self.live_drawing(mode).is_some() {
            return true;
        }
        let Some(from) = self.live_panning_from(mode) else {
            return false;
        };
        let fitted = contained(stage, self.aspect_ratio());
        self.view.pan_by(point(
            (position.x - from.x) / fitted.size.width,
            (position.y - from.y) / fitted.size.height,
        ));
        self.panning_from = Some(position);
        true
    }

    pub fn release(&mut self, mode: LightboxMode) -> Release {
        self.panning_from = None;
        let drawing = self.live_drawing(mode);
        self.drawing = None;
        let (Some(drawing), Some(stage)) = (drawing, self.stage.get()) else {
            return Release::Nothing;
        };
        let shown = self.image_bounds(stage).size;
        let dragged = size(
            shown.width * (drawing.to.x - drawing.from.x).abs(),
            shown.height * (drawing.to.y - drawing.from.y).abs(),
        );
        if dragged.width < CLICK_SLOP && dragged.height < CLICK_SLOP {
            return Release::Clicked(drawing.from);
        }
        Release::Drew(pixel_region_of(drawing.from, drawing.to, self.details))
    }

    fn live_panning_from(&self, mode: LightboxMode) -> Option<Point<Pixels>> {
        self.panning_from
            .filter(|_| self.tool(mode) == LightboxTool::Pan)
    }

    fn live_drawing(&self, mode: LightboxMode) -> Option<RegionDrag> {
        self.drawing
            .filter(|_| self.tool(mode) == LightboxTool::Region)
    }

    fn drawing_fractions(&self, mode: LightboxMode) -> Option<Bounds<f32>> {
        let RegionDrag { from, to } = self.live_drawing(mode)?;
        Some(Bounds::from_corners(
            point(from.x.min(to.x), from.y.min(to.y)),
            point(from.x.max(to.x), from.y.max(to.y)),
        ))
    }

    pub fn fractions_of(&self, region: PixelRegion) -> Bounds<f32> {
        fractions_of(region, self.details)
    }

    fn image_bounds(&self, stage: Bounds<Pixels>) -> Bounds<Pixels> {
        let fitted = contained(stage, self.aspect_ratio());
        Bounds::new(
            point(
                fitted.origin.x + fitted.size.width * self.view.offset().x,
                fitted.origin.y + fitted.size.height * self.view.offset().y,
            ),
            size(
                fitted.size.width * self.view.zoom(),
                fitted.size.height * self.view.zoom(),
            ),
        )
    }
}

fn contained(within: Bounds<Pixels>, aspect_ratio: f32) -> Bounds<Pixels> {
    let fits = if within.size.width / within.size.height > aspect_ratio {
        size(within.size.height * aspect_ratio, within.size.height)
    } else {
        size(within.size.width, within.size.width / aspect_ratio)
    };
    Bounds::new(
        point(
            within.origin.x + (within.size.width - fits.width) / 2.,
            within.origin.y + (within.size.height - fits.height) / 2.,
        ),
        fits,
    )
}

fn fraction_of(within: Bounds<Pixels>, position: Point<Pixels>) -> Point<f32> {
    point(
        (position.x - within.origin.x) / within.size.width,
        (position.y - within.origin.y) / within.size.height,
    )
}

fn image_fraction_at(image: Bounds<Pixels>, position: Point<Pixels>) -> Point<f32> {
    let at = fraction_of(image, position);
    point(at.x.clamp(0., 1.), at.y.clamp(0., 1.))
}

enum RegionComment<'a> {
    Drafted(&'a AnnotationDraft),
    Recorded(RecordedRegion<'a>),
}

struct ShownRegion<'a> {
    comment: RegionComment<'a>,
    region: PixelRegion,
}

fn shown_regions<'a>(
    lightbox: &Lightbox,
    decision: Option<&OpenDecision<'a>>,
    annotated: &AnnotatedDoc,
) -> Vec<ShownRegion<'a>> {
    match decision {
        Some(OpenDecision::Drafting(draft)) => draft
            .annotations()
            .iter()
            .filter_map(|annotation| {
                Some(ShownRegion {
                    comment: RegionComment::Drafted(annotation),
                    region: lightbox.region_of(annotation.anchor.on_doc()?)?,
                })
            })
            .collect(),
        Some(decided @ OpenDecision::Decided(_)) => decided
            .recorded_regions(annotated)
            .into_iter()
            .filter_map(|recorded| {
                Some(ShownRegion {
                    region: lightbox.region_of(&recorded.anchor)?,
                    comment: RegionComment::Recorded(recorded),
                })
            })
            .collect(),
        None => Vec::new(),
    }
}

struct RegionCard {
    id: ElementId,
    off_stage: OffStage,
    content: AnyElement,
}

fn region_card(
    lightbox: &Lightbox,
    card: RegionCard,
    placed: CardPlacement,
    cx: &Context<QueueWindow>,
) -> Option<AnyElement> {
    let stage = placed.stage;
    let theme = cx.theme();
    let RegionCard {
        id,
        off_stage,
        content,
    } = card;
    let height = lightbox
        .measured_card_heights
        .borrow()
        .get(&id)
        .copied()
        .unwrap_or(REGION_CARD_UNMEASURED_HEIGHT);
    let at = card_origin(placed, height, off_stage)?;
    let measured_card_heights = Rc::clone(&lightbox.measured_card_heights);
    let measured = id.clone();
    Some(
        div()
            .id(id)
            .test_support()
            .absolute()
            .left(at.x - stage.origin.x)
            .top(at.y - stage.origin.y)
            .w(REGION_CARD_WIDTH)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .popover_style(cx)
                    .when(off_stage == OffStage::KeepOnStage, |unsaved| {
                        unsaved.p_3().border_1().border_color(theme.info)
                    })
                    .child(content),
            )
            .child(
                canvas(
                    move |bounds, window, _| {
                        let height = bounds.size.height;
                        if measured_card_heights.borrow_mut().insert(measured, height)
                            != Some(height)
                        {
                            window.on_next_frame(|window, _| window.refresh());
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .into_any_element(),
    )
}

fn within(image: Bounds<Pixels>, fractions: Bounds<f32>) -> Bounds<Pixels> {
    Bounds::new(
        point(
            image.origin.x + image.size.width * fractions.origin.x,
            image.origin.y + image.size.height * fractions.origin.y,
        ),
        size(
            image.size.width * fractions.size.width,
            image.size.height * fractions.size.height,
        ),
    )
}

#[derive(Clone, Copy)]
struct CardPlacement<'a> {
    region: Bounds<Pixels>,
    stage: Bounds<Pixels>,
    outlined: &'a [Bounds<Pixels>],
}

fn card_origin(
    placed: CardPlacement,
    card_height: Pixels,
    off_stage: OffStage,
) -> Option<Point<Pixels>> {
    let CardPlacement {
        region,
        stage,
        outlined,
    } = placed;
    if off_stage == OffStage::Hide && !region.intersects(&stage) {
        return None;
    }
    let furthest = point(
        stage.right() - REGION_CARD_WIDTH,
        stage.bottom() - card_height,
    );
    let on_stage = |at: Point<Pixels>| {
        point(
            at.x.min(furthest.x).max(stage.left()),
            at.y.min(furthest.y).max(stage.top()),
        )
    };
    let right = point(region.right() + REGION_CARD_GAP, region.top());
    let left = point(
        region.left() - REGION_CARD_GAP - REGION_CARD_WIDTH,
        region.top(),
    );
    let below = point(region.left(), region.bottom() + REGION_CARD_GAP);
    let above = point(region.left(), region.top() - REGION_CARD_GAP - card_height);
    let fitting = [
        (right, right.x + REGION_CARD_WIDTH <= stage.right()),
        (left, left.x >= stage.left()),
        (below, below.y + card_height <= stage.bottom()),
        (above, above.y >= stage.top()),
    ]
    .into_iter()
    .filter(|(_, fits)| *fits)
    .map(|(at, _)| on_stage(at))
    .collect::<Vec<_>>();
    let covers_no_region = |at: &Point<Pixels>| {
        let card = Bounds::new(*at, size(REGION_CARD_WIDTH, card_height));
        !outlined.iter().any(|outline| outline.intersects(&card))
    };
    let roomier = if region.top() - stage.top() > stage.bottom() - region.bottom() {
        above
    } else {
        below
    };
    Some(
        fitting
            .iter()
            .copied()
            .find(covers_no_region)
            .or_else(|| fitting.first().copied())
            .unwrap_or_else(|| on_stage(roomier)),
    )
}

fn cursor_for(lightbox: &Lightbox, mode: LightboxMode) -> CursorStyle {
    match lightbox.tool(mode) {
        LightboxTool::Zoom => CursorStyle::PointingHand,
        LightboxTool::Pan if lightbox.live_panning_from(mode).is_some() => CursorStyle::ClosedHand,
        LightboxTool::Pan => CursorStyle::OpenHand,
        LightboxTool::Region => CursorStyle::Crosshair,
    }
}

fn top_bar(
    lightbox: &Lightbox,
    mode: LightboxMode,
    alt: SharedString,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let theme = cx.theme();
    div()
        .id("lightbox-tools")
        .w_full()
        .flex()
        .items_center()
        .gap_1()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(theme.border)
        .child(div().flex_1().min_w_0().truncate().text_sm().child(alt))
        .children(
            mode.tools()
                .iter()
                .map(|tool| tool_button(*tool, lightbox.tool(mode) == *tool, cx)),
        )
        .child(
            Button::new("close-lightbox")
                .small()
                .ghost()
                .icon(Icon::new(IconName::Close))
                .tooltip("Close")
                .accessibility_label("Close")
                .on_click(cx.listener(|queue_window, _: &ClickEvent, window, cx| {
                    queue_window.dismiss_lightbox(window, cx);
                })),
        )
        .into_any_element()
}

fn tool_button(tool: LightboxTool, selected: bool, cx: &Context<QueueWindow>) -> Button {
    let (id, icon, label) = match tool {
        LightboxTool::Zoom => (
            "lightbox-zoom",
            IconName::ZoomIn,
            "Zoom: click to zoom in, ⌥-click to zoom out",
        ),
        LightboxTool::Pan => (
            "lightbox-pan",
            IconName::Hand,
            "Pan: drag to move a zoomed image",
        ),
        LightboxTool::Region => (
            "lightbox-region",
            IconName::SquareDashed,
            "Comment on a region",
        ),
    };
    Button::new(id)
        .small()
        .ghost()
        .icon(Icon::new(icon))
        .tooltip(label)
        .accessibility_label(label)
        .selected(selected)
        .on_click(cx.listener(move |queue_window, _: &ClickEvent, _, cx| {
            queue_window.choose_lightbox_tool(tool, cx)
        }))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use gpui_kit::px;
    use obelus_protocol::test_support::{image_details, png_header};

    use super::*;
    use crate::content::MarkdownDoc;

    fn opened(width: u32, height: u32) -> Lightbox {
        Lightbox::of(
            1,
            DocImage {
                name: "queue.png".into(),
                alt: "the queue".into(),
                source: "![the queue](queue.png)".into(),
            },
            0,
            Arc::new(Image::from_bytes(
                gpui_kit::ImageFormat::Png,
                png_header(width, height),
            )),
            image_details(width, height),
        )
    }

    fn stepped(from: usize, direction: StepDirection, unopenable: &[usize]) -> Option<usize> {
        step_from(from, 4, direction, |position| {
            (!unopenable.contains(&position)).then_some(position)
        })
    }

    #[test]
    fn a_step_opens_the_nearest_image_that_opens_and_stops_at_either_end() {
        assert_eq!(stepped(1, StepDirection::Next, &[]), Some(2));
        assert_eq!(stepped(1, StepDirection::Previous, &[]), Some(0));
        assert_eq!(stepped(0, StepDirection::Next, &[1, 2]), Some(3));
        assert_eq!(stepped(3, StepDirection::Previous, &[2, 1]), Some(0));
        assert_eq!(stepped(3, StepDirection::Next, &[]), None);
        assert_eq!(stepped(0, StepDirection::Previous, &[]), None);
        assert_eq!(stepped(1, StepDirection::Next, &[2, 3]), None);
    }

    fn shown_in(stage: Bounds<Pixels>, width: u32, height: u32) -> Lightbox {
        let lightbox = opened(width, height);
        lightbox.stage.set(Some(stage));
        lightbox
    }

    fn stage() -> Bounds<Pixels> {
        Bounds::new(point(px(100.), px(50.)), size(px(400.), px(200.)))
    }

    fn filling_the_stage() -> Lightbox {
        shown_in(stage(), 1200, 600)
    }

    #[test]
    fn a_lightbox_opens_fitted_with_the_region_tool() {
        let lightbox = filling_the_stage();

        assert_eq!(
            lightbox.tool(LightboxMode::Commenting),
            LightboxTool::Region
        );
        assert_eq!(lightbox.view, ZoomedView::default());
    }

    #[test]
    fn reading_offers_only_zoom_and_pan_and_falls_back_to_pan() {
        let mut lightbox = filling_the_stage();

        assert_eq!(lightbox.tool(LightboxMode::Reading), LightboxTool::Pan);
        assert_eq!(
            LightboxMode::Reading.tools(),
            [LightboxTool::Zoom, LightboxTool::Pan]
        );
        lightbox.choose(LightboxTool::Region, LightboxMode::Reading);
        assert_eq!(lightbox.tool(LightboxMode::Reading), LightboxTool::Pan);
    }

    #[test]
    fn a_session_decided_under_an_open_lightbox_takes_away_the_region_tool() {
        let mut lightbox = filling_the_stage();
        assert_eq!(
            lightbox.tool(LightboxMode::Commenting),
            LightboxTool::Region
        );

        assert_eq!(lightbox.tool(LightboxMode::Reading), LightboxTool::Pan);
        lightbox.press(point(px(200.), px(100.)), false, LightboxMode::Reading);
        lightbox.drag_to(point(px(300.), px(150.)), LightboxMode::Reading);
        assert_eq!(lightbox.drawing_fractions(LightboxMode::Reading), None);
        assert_eq!(lightbox.release(LightboxMode::Reading), Release::Nothing);
    }

    fn recorded_on(lightbox: &Lightbox, regions: &[[u32; 4]]) -> Vec<RecordedRegion<'static>> {
        let doc = MarkdownDoc::parse("# Queue\n\n![the queue](queue.png)\n");
        regions
            .iter()
            .enumerate()
            .map(|(index, region)| RecordedRegion {
                index,
                anchor: DocAnchor::on_image_region(
                    1,
                    lightbox.image(),
                    PixelRegion::try_from(*region).unwrap(),
                    &doc,
                    Path::new("/repos/alpha/doc.md"),
                )
                .expect("block 1 holds the image"),
                comment: "",
            })
            .collect()
    }

    fn shown(lightbox: &Lightbox, recorded: &[RecordedRegion]) -> Option<usize> {
        lightbox.recorded_under_pointer(recorded)
    }

    #[test]
    fn a_recorded_region_is_shown_while_the_pointer_is_over_it() {
        let mut lightbox = filling_the_stage();
        let recorded = recorded_on(&lightbox, &[[300, 150, 300, 150]]);

        assert_eq!(shown(&lightbox, &recorded), None);
        lightbox.point_at(Some(point(px(250.), px(125.))));
        assert_eq!(shown(&lightbox, &recorded), Some(0));
        lightbox.point_at(Some(point(px(350.), px(125.))));
        assert_eq!(shown(&lightbox, &recorded), None);
        lightbox.point_at(Some(point(px(250.), px(125.))));
        lightbox.point_at(None);
        assert_eq!(shown(&lightbox, &recorded), None);
    }

    #[test]
    fn of_nested_recorded_regions_under_the_pointer_the_innermost_is_shown() {
        let mut lightbox = filling_the_stage();
        let recorded = recorded_on(&lightbox, &[[300, 150, 300, 150], [0, 0, 1200, 600]]);

        lightbox.point_at(Some(point(px(250.), px(125.))));
        assert_eq!(shown(&lightbox, &recorded), Some(0));
        lightbox.point_at(Some(point(px(350.), px(125.))));
        assert_eq!(shown(&lightbox, &recorded), Some(1));
    }

    #[test]
    fn a_zoom_shows_the_recorded_region_it_brings_under_a_still_pointer() {
        let mut lightbox = filling_the_stage();
        let recorded = recorded_on(&lightbox, &[[550, 200, 100, 100], [1000, 400, 150, 150]]);
        lightbox.choose(LightboxTool::Zoom, LightboxMode::Commenting);
        lightbox.press(point(px(150.), px(60.)), false, LightboxMode::Commenting);
        lightbox.point_at(Some(point(px(450.), px(200.))));
        assert_eq!(shown(&lightbox, &recorded), Some(0));

        lightbox.press(point(px(450.), px(200.)), true, LightboxMode::Commenting);

        assert_eq!(lightbox.view, ZoomedView::default());
        assert_eq!(shown(&lightbox, &recorded), Some(1));
    }

    #[test]
    fn a_drag_carries_the_pointer_off_a_recorded_region() {
        let mut lightbox = filling_the_stage();
        let recorded = recorded_on(&lightbox, &[[300, 150, 300, 150]]);
        lightbox.choose(LightboxTool::Pan, LightboxMode::Commenting);

        lightbox.press(point(px(250.), px(125.)), false, LightboxMode::Commenting);
        assert_eq!(shown(&lightbox, &recorded), Some(0));
        lightbox.drag_to(point(px(450.), px(125.)), LightboxMode::Commenting);

        assert_eq!(shown(&lightbox, &recorded), None);
    }

    #[test]
    fn a_press_outside_the_image_is_reported_and_changes_nothing() {
        let mut lightbox = filling_the_stage();
        lightbox.choose(LightboxTool::Zoom, LightboxMode::Commenting);

        assert_eq!(
            lightbox.press(point(px(99.), px(100.)), false, LightboxMode::Commenting),
            Press::OutsideImage
        );
        assert_eq!(lightbox.view, ZoomedView::default());
    }

    #[test]
    fn a_press_beside_an_image_narrower_than_the_stage_is_outside_it() {
        let mut square = shown_in(stage(), 300, 300);

        assert_eq!(
            square.press(point(px(150.), px(150.)), false, LightboxMode::Commenting),
            Press::OutsideImage
        );
        assert_eq!(
            square.press(point(px(250.), px(150.)), false, LightboxMode::Commenting),
            Press::OnImage
        );
        assert_eq!(
            square.image_bounds(stage()),
            Bounds::new(point(px(200.), px(50.)), size(px(200.), px(200.)))
        );
    }

    #[test]
    fn a_zoomed_image_reaches_past_the_stage() {
        let mut lightbox = filling_the_stage();
        lightbox.view.zoom_at(point(0.5, 0.5), 2.);

        assert_eq!(
            lightbox.image_bounds(stage()),
            Bounds::new(point(px(-100.), px(-50.)), size(px(800.), px(400.)))
        );
    }

    #[test]
    fn before_it_is_laid_out_every_press_is_outside_the_image() {
        let mut lightbox = filling_the_stage();
        lightbox.stage.set(None);

        assert_eq!(
            lightbox.press(point(px(300.), px(150.)), false, LightboxMode::Commenting),
            Press::OutsideImage
        );
    }

    #[test]
    fn the_zoom_tool_zooms_in_on_a_click_and_out_on_an_option_click() {
        let mut lightbox = filling_the_stage();
        lightbox.choose(LightboxTool::Zoom, LightboxMode::Commenting);
        let at_quarter = point(px(200.), px(100.));

        assert_eq!(
            lightbox.press(at_quarter, false, LightboxMode::Commenting),
            Press::OnImage
        );
        let mut expected = ZoomedView::default();
        expected.zoom_at(point(0.25, 0.25), 2.);
        assert_eq!(lightbox.view, expected);

        lightbox.press(at_quarter, true, LightboxMode::Commenting);
        assert_eq!(lightbox.view, ZoomedView::default());
    }

    #[test]
    fn the_pan_tool_moves_a_zoomed_image_by_the_drag_as_a_share_of_the_fitted_image() {
        let mut lightbox = filling_the_stage();
        lightbox.view.zoom_at(point(0.5, 0.5), 4.);
        let before = lightbox.view.offset();
        lightbox.choose(LightboxTool::Pan, LightboxMode::Commenting);

        lightbox.press(point(px(300.), px(150.)), false, LightboxMode::Commenting);
        assert!(lightbox.drag_to(point(px(400.), px(100.)), LightboxMode::Commenting));
        lightbox.release(LightboxMode::Commenting);

        let after = lightbox.view.offset();
        assert_eq!((after.x - before.x, after.y - before.y), (0.25, -0.25));
        assert!(!lightbox.drag_to(point(px(450.), px(100.)), LightboxMode::Commenting));
    }

    #[test]
    fn the_region_tool_leaves_the_view_alone() {
        let mut lightbox = filling_the_stage();
        lightbox.view.zoom_at(point(0.5, 0.5), 2.);
        let before = lightbox.view;

        assert_eq!(
            lightbox.press(point(px(300.), px(150.)), false, LightboxMode::Commenting),
            Press::OnImage
        );
        assert!(lightbox.drag_to(point(px(350.), px(150.)), LightboxMode::Commenting));
        lightbox.release(LightboxMode::Commenting);
        assert_eq!(lightbox.view, before);
    }

    fn drawing_from_the_middle(lightbox: &mut Lightbox) {
        lightbox.press(point(px(200.), px(100.)), false, LightboxMode::Commenting);
        lightbox.drag_to(point(px(300.), px(150.)), LightboxMode::Commenting);
    }

    #[test]
    fn a_region_being_drawn_is_not_shown_or_extended_while_the_mode_offers_no_region_tool() {
        let mut lightbox = filling_the_stage();
        drawing_from_the_middle(&mut lightbox);

        assert_eq!(lightbox.drawing_fractions(LightboxMode::Reading), None);
        assert!(!lightbox.drag_to(point(px(400.), px(200.)), LightboxMode::Reading));
        assert_eq!(lightbox.view, ZoomedView::default());
    }

    #[test]
    fn a_region_being_drawn_follows_the_pointer_back_once_the_region_tool_returns() {
        let mut lightbox = filling_the_stage();
        drawing_from_the_middle(&mut lightbox);
        lightbox.drag_to(point(px(400.), px(200.)), LightboxMode::Reading);

        assert_eq!(
            lightbox.drawing_fractions(LightboxMode::Commenting),
            Some(Bounds::new(point(0.25, 0.25), size(0.5, 0.5)))
        );
        assert_eq!(
            lightbox.release(LightboxMode::Commenting),
            region([300, 150, 600, 300])
        );
    }

    #[test]
    fn a_pan_under_way_stops_moving_the_image_once_the_pan_tool_is_gone() {
        let mut lightbox = filling_the_stage();
        lightbox.view.zoom_at(point(0.5, 0.5), 4.);
        let before = lightbox.view;
        lightbox.press(point(px(300.), px(150.)), false, LightboxMode::Reading);

        assert!(!lightbox.drag_to(point(px(400.), px(100.)), LightboxMode::Commenting));
        assert_eq!(lightbox.view, before);
        assert_eq!(
            cursor_for(&lightbox, LightboxMode::Commenting),
            CursorStyle::Crosshair
        );
    }

    #[test]
    fn a_region_being_drawn_released_while_the_mode_offers_no_region_tool_draws_nothing() {
        let mut lightbox = filling_the_stage();
        drawing_from_the_middle(&mut lightbox);

        assert_eq!(lightbox.release(LightboxMode::Reading), Release::Nothing);
        assert_eq!(lightbox.drawing_fractions(LightboxMode::Commenting), None);
    }

    fn region(region: [u32; 4]) -> Release {
        Release::Drew(PixelRegion::try_from(region).unwrap())
    }

    fn drag(lightbox: &mut Lightbox, from: (f32, f32), to: (f32, f32)) -> Release {
        lightbox.press(
            point(px(from.0), px(from.1)),
            false,
            LightboxMode::Commenting,
        );
        lightbox.drag_to(point(px(to.0), px(to.1)), LightboxMode::Commenting);
        lightbox.release(LightboxMode::Commenting)
    }

    #[test]
    fn dragging_with_the_region_tool_draws_a_region_in_the_images_own_pixels() {
        let mut lightbox = filling_the_stage();

        assert_eq!(
            drag(&mut lightbox, (200., 100.), (300., 150.)),
            region([300, 150, 300, 150])
        );
        assert_eq!(
            drag(&mut lightbox, (300., 150.), (200., 100.)),
            region([300, 150, 300, 150])
        );
    }

    #[test]
    fn a_region_drawn_on_a_zoomed_image_is_in_the_same_pixels_as_on_a_fitted_one() {
        let mut lightbox = filling_the_stage();
        lightbox.view.zoom_at(point(0.5, 0.5), 2.);

        assert_eq!(
            drag(&mut lightbox, (300., 150.), (500., 250.)),
            region([600, 300, 300, 150])
        );
    }

    #[test]
    fn a_region_dragged_past_the_image_stops_at_its_edges() {
        let mut lightbox = filling_the_stage();

        assert_eq!(
            drag(&mut lightbox, (450., 200.), (900., 900.)),
            region([1050, 450, 150, 150])
        );
        assert_eq!(
            drag(&mut lightbox, (200., 100.), (0., 0.)),
            region([0, 0, 300, 150])
        );
    }

    #[test]
    fn a_region_drag_shorter_than_the_slop_is_a_click_at_that_share_of_the_image() {
        let mut lightbox = filling_the_stage();

        assert_eq!(
            drag(&mut lightbox, (200., 100.), (203., 102.)),
            Release::Clicked(point(0.25, 0.25))
        );
        assert_eq!(lightbox.release(LightboxMode::Commenting), Release::Nothing);
    }

    #[test]
    fn a_region_being_drawn_is_shown_as_a_share_of_the_image_and_choosing_a_tool_drops_it() {
        let mut lightbox = filling_the_stage();
        lightbox.press(point(px(300.), px(150.)), false, LightboxMode::Commenting);
        lightbox.drag_to(point(px(200.), px(100.)), LightboxMode::Commenting);

        assert_eq!(
            lightbox.drawing_fractions(LightboxMode::Commenting),
            Some(Bounds::new(point(0.25, 0.25), size(0.25, 0.25)))
        );
        lightbox.choose(LightboxTool::Zoom, LightboxMode::Commenting);
        assert_eq!(lightbox.drawing_fractions(LightboxMode::Commenting), None);
        assert_eq!(lightbox.release(LightboxMode::Commenting), Release::Nothing);
    }

    fn region_at(x: f32, y: f32, width: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(50.)))
    }

    fn card_among(
        region: Bounds<Pixels>,
        outlined: &[Bounds<Pixels>],
        card_height: f32,
        off_stage: OffStage,
    ) -> Option<Point<Pixels>> {
        card_origin(
            CardPlacement {
                region,
                stage: Bounds::new(point(px(0.), px(0.)), size(px(1000.), px(600.))),
                outlined,
            },
            px(card_height),
            off_stage,
        )
    }

    fn card_at(
        x: f32,
        y: f32,
        width: f32,
        card_height: f32,
        off_stage: OffStage,
    ) -> Option<Point<Pixels>> {
        let region = region_at(x, y, width);
        card_among(region, &[region], card_height, off_stage)
    }

    #[test]
    fn a_comment_card_moves_round_its_region_to_clear_a_neighbouring_region() {
        let region = region_at(300., 100., 200.);
        let beside = region_at(600., 150., 100.);
        let below_left = region_at(0., 200., 100.);

        assert_eq!(
            card_among(region, &[region, beside], 160., OffStage::Hide),
            Some(point(px(8.), px(100.)))
        );
        assert_eq!(
            card_among(region, &[region, beside, below_left], 160., OffStage::Hide),
            Some(point(px(300.), px(162.)))
        );
    }

    #[test]
    fn a_comment_card_with_no_clear_spot_sits_where_it_would_without_neighbours() {
        let region = region_at(300., 100., 200.);
        let everywhere = region_at(0., 0., 1000.);
        let filling = Bounds::new(point(px(0.), px(0.)), size(px(1000.), px(600.)));

        assert_eq!(
            card_among(region, &[region, everywhere, filling], 160., OffStage::Hide),
            Some(point(px(512.), px(100.)))
        );
    }

    #[test]
    fn a_comment_card_sits_beside_its_region_and_inside_the_stage() {
        assert_eq!(
            card_at(100., 100., 200., 160., OffStage::Hide),
            Some(point(px(312.), px(100.)))
        );
        assert_eq!(
            card_at(700., 100., 200., 160., OffStage::Hide),
            Some(point(px(408.), px(100.)))
        );
    }

    #[test]
    fn a_comment_card_with_no_room_beside_its_region_sits_below_it_or_else_above_it() {
        assert_eq!(
            card_at(50., 100., 900., 160., OffStage::Hide),
            Some(point(px(50.), px(162.)))
        );
        assert_eq!(
            card_at(50., 500., 900., 160., OffStage::Hide),
            Some(point(px(50.), px(328.)))
        );
    }

    #[test]
    fn a_comment_card_with_no_room_around_its_region_takes_the_roomier_side_inside_the_stage() {
        assert_eq!(
            card_at(0., 280., 1000., 300., OffStage::Hide),
            Some(point(px(0.), px(0.)))
        );
        assert_eq!(
            card_at(0., 260., 1000., 300., OffStage::Hide),
            Some(point(px(0.), px(300.)))
        );
    }

    #[test]
    fn a_comment_card_for_a_region_running_off_the_stage_bottom_sits_above_it() {
        assert_eq!(
            card_at(50., 580., 900., 160., OffStage::Hide),
            Some(point(px(50.), px(408.)))
        );
    }

    #[test]
    fn a_comment_card_near_the_bottom_rises_by_its_whole_height() {
        assert_eq!(
            card_at(100., 500., 200., 300., OffStage::Hide),
            Some(point(px(312.), px(300.)))
        );
        assert_eq!(
            card_at(100., 500., 200., 40., OffStage::Hide),
            Some(point(px(312.), px(500.)))
        );
    }

    #[test]
    fn a_comment_card_taller_than_the_stage_starts_at_its_top() {
        assert_eq!(
            card_at(100., 100., 200., 900., OffStage::Hide),
            Some(point(px(312.), px(0.)))
        );
    }

    #[test]
    fn a_saved_comment_card_is_hidden_while_its_region_is_out_of_view() {
        assert_eq!(card_at(-300., 100., 200., 160., OffStage::Hide), None);
        assert_eq!(card_at(1100., 100., 200., 160., OffStage::Hide), None);
        assert_eq!(card_at(100., 650., 200., 160., OffStage::Hide), None);
        assert_eq!(card_at(100., -60., 200., 160., OffStage::Hide), None);
    }

    #[test]
    fn an_unsaved_comment_card_stays_on_the_stage_while_its_region_is_out_of_view() {
        assert_eq!(
            card_at(-300., 100., 200., 160., OffStage::KeepOnStage),
            Some(point(px(0.), px(100.)))
        );
        assert_eq!(
            card_at(1100., 100., 200., 160., OffStage::KeepOnStage),
            Some(point(px(720.), px(100.)))
        );
    }

    #[test]
    fn a_comment_card_stays_beside_a_region_partly_in_view() {
        assert_eq!(
            card_at(-100., 100., 200., 160., OffStage::Hide),
            Some(point(px(112.), px(100.)))
        );
        assert_eq!(
            card_at(100., -20., 200., 160., OffStage::Hide),
            Some(point(px(312.), px(0.)))
        );
    }
}
