use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Icon, Selectable, Sizable};
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Context, CursorStyle, FocusHandle, Image, ImageSource,
    InteractiveElement, IntoElement, KeyBinding, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, Role, SharedString, Styled, TestSupportExt,
    actions, canvas, div, img, point, prelude::*, size,
};
use obelus_protocol::AttachmentDetails;

use crate::content::DocImage;
use crate::ui::QueueWindow;
use crate::ui::annotation::DocSpot;
use crate::ui::image_zoom::ZoomedView;
use crate::ui::window::QUEUE_WINDOW_CONTEXT;

actions!(lightbox, [CloseLightbox]);

const ZOOM_STEP: f32 = 2.;

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "escape",
        CloseLightbox,
        Some(QUEUE_WINDOW_CONTEXT),
    )]);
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
pub enum Press {
    OnImage,
    OutsideImage,
}

pub struct Lightbox {
    #[expect(
        dead_code,
        reason = "obelus-akd7 anchors a region comment to the block or cell the image sits in"
    )]
    spot: DocSpot,
    image: DocImage,
    drawn: Arc<Image>,
    mode: LightboxMode,
    aspect_ratio: f32,
    returns_focus_to: Option<FocusHandle>,
    tool: LightboxTool,
    view: ZoomedView,
    stage: Rc<Cell<Option<Bounds<Pixels>>>>,
    panning_from: Option<Point<Pixels>>,
}

impl Lightbox {
    pub fn of(
        spot: DocSpot,
        image: DocImage,
        drawn: Arc<Image>,
        details: AttachmentDetails,
        mode: LightboxMode,
    ) -> Option<Self> {
        let AttachmentDetails::Image { width, height } = details;
        if width == 0 || height == 0 {
            return None;
        }
        Some(Self {
            spot,
            image,
            drawn,
            mode,
            aspect_ratio: width as f32 / height as f32,
            returns_focus_to: None,
            tool: mode.first_tool(),
            view: ZoomedView::default(),
            stage: Rc::default(),
            panning_from: None,
        })
    }

    pub fn return_focus_to(&mut self, focused: Option<FocusHandle>) {
        self.returns_focus_to = focused;
    }

    pub fn returns_focus_to(&self) -> Option<&FocusHandle> {
        self.returns_focus_to.as_ref()
    }

    pub fn choose(&mut self, tool: LightboxTool) {
        if !self.mode.tools().contains(&tool) {
            return;
        }
        self.tool = tool;
        self.panning_from = None;
    }

    pub fn press(&mut self, position: Point<Pixels>, zooming_out: bool) -> Press {
        let Some(stage) = self.stage.get() else {
            return Press::OutsideImage;
        };
        if !self.image_bounds(stage).contains(&position) {
            return Press::OutsideImage;
        }
        let fitted = contained(stage, self.aspect_ratio);
        match self.tool {
            LightboxTool::Zoom => {
                let factor = if zooming_out {
                    ZOOM_STEP.recip()
                } else {
                    ZOOM_STEP
                };
                self.view.zoom_at(fraction_of(fitted, position), factor);
            }
            LightboxTool::Pan => self.panning_from = Some(position),
            LightboxTool::Region => {}
        }
        Press::OnImage
    }

    pub fn drag_to(&mut self, position: Point<Pixels>) -> bool {
        let (Some(from), Some(stage)) = (self.panning_from, self.stage.get()) else {
            return false;
        };
        let fitted = contained(stage, self.aspect_ratio);
        self.view.pan_by(point(
            (position.x - from.x) / fitted.size.width,
            (position.y - from.y) / fitted.size.height,
        ));
        self.panning_from = Some(position);
        true
    }

    pub fn release(&mut self) {
        self.panning_from = None;
    }

    fn image_bounds(&self, stage: Bounds<Pixels>) -> Bounds<Pixels> {
        let fitted = contained(stage, self.aspect_ratio);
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

pub fn lightbox(lightbox: &Lightbox, cx: &Context<QueueWindow>) -> AnyElement {
    let theme = cx.theme();
    let alt = SharedString::from(lightbox.image.alt.clone());
    let stage_bounds = Rc::clone(&lightbox.stage);
    let drawn = lightbox.stage.get().map(|stage| {
        let image_bounds = lightbox.image_bounds(stage);
        div()
            .id("lightbox-zoomed")
            .test_support()
            .absolute()
            .left(image_bounds.origin.x - stage.origin.x)
            .top(image_bounds.origin.y - stage.origin.y)
            .w(image_bounds.size.width)
            .h(image_bounds.size.height)
            .child(img(ImageSource::Image(Arc::clone(&lightbox.drawn))).size_full())
    });
    let stage = div()
        .id("lightbox-stage")
        .role(Role::Image)
        .test_support()
        .aria_label(alt.clone())
        .relative()
        .size_full()
        .cursor(cursor_for(lightbox))
        .children(drawn)
        .child(
            canvas(
                move |bounds, window, _| {
                    if stage_bounds.replace(Some(bounds)) != Some(bounds) {
                        window.refresh();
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
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|queue_window, _: &MouseUpEvent, _, cx| {
                queue_window.release_in_lightbox(cx)
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|queue_window, _: &MouseUpEvent, _, cx| {
                queue_window.release_in_lightbox(cx)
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
        .child(top_bar(lightbox, alt, cx))
        .child(viewport)
        .into_any_element()
}

fn cursor_for(lightbox: &Lightbox) -> CursorStyle {
    match lightbox.tool {
        LightboxTool::Zoom => CursorStyle::PointingHand,
        LightboxTool::Pan if lightbox.panning_from.is_some() => CursorStyle::ClosedHand,
        LightboxTool::Pan => CursorStyle::OpenHand,
        LightboxTool::Region => CursorStyle::Crosshair,
    }
}

fn top_bar(lightbox: &Lightbox, alt: SharedString, cx: &Context<QueueWindow>) -> AnyElement {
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
            lightbox
                .mode
                .tools()
                .iter()
                .map(|tool| tool_button(lightbox, *tool, cx)),
        )
        .child(
            Button::new("close-lightbox")
                .small()
                .ghost()
                .icon(Icon::new(IconName::Close))
                .tooltip("Close")
                .accessibility_label("Close")
                .on_click(cx.listener(|queue_window, _: &ClickEvent, window, cx| {
                    queue_window.close_lightbox(window, cx)
                })),
        )
        .into_any_element()
}

fn tool_button(lightbox: &Lightbox, tool: LightboxTool, cx: &Context<QueueWindow>) -> Button {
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
        .selected(lightbox.tool == tool)
        .on_click(cx.listener(move |queue_window, _: &ClickEvent, _, cx| {
            queue_window.choose_lightbox_tool(tool, cx)
        }))
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;
    use obelus_protocol::test_support::png_header;

    use super::*;

    fn opened(width: u32, height: u32, mode: LightboxMode) -> Option<Lightbox> {
        Lightbox::of(
            DocSpot::block(1),
            DocImage {
                name: "queue.png".into(),
                alt: "the queue".into(),
            },
            Arc::new(Image::from_bytes(
                gpui_kit::ImageFormat::Png,
                png_header(width, height),
            )),
            AttachmentDetails::Image { width, height },
            mode,
        )
    }

    #[test]
    fn an_image_without_area_does_not_open() {
        assert!(opened(0, 10, LightboxMode::Commenting).is_none());
        assert!(opened(10, 0, LightboxMode::Commenting).is_none());
    }

    fn shown_in(stage: Bounds<Pixels>, width: u32, height: u32) -> Lightbox {
        let lightbox = opened(width, height, LightboxMode::Commenting)
            .expect("an image with both dimensions opens");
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

        assert_eq!(lightbox.tool, LightboxTool::Region);
        assert_eq!(lightbox.view, ZoomedView::default());
    }

    #[test]
    fn a_lightbox_on_a_decided_session_offers_only_zoom_and_pan_and_opens_on_pan() {
        let mut lightbox =
            opened(1200, 600, LightboxMode::Reading).expect("an image with both dimensions opens");

        assert_eq!(lightbox.tool, LightboxTool::Pan);
        assert_eq!(
            lightbox.mode.tools(),
            [LightboxTool::Zoom, LightboxTool::Pan]
        );
        lightbox.choose(LightboxTool::Region);
        assert_eq!(lightbox.tool, LightboxTool::Pan);
    }

    #[test]
    fn a_press_outside_the_image_is_reported_and_changes_nothing() {
        let mut lightbox = filling_the_stage();
        lightbox.choose(LightboxTool::Zoom);

        assert_eq!(
            lightbox.press(point(px(99.), px(100.)), false),
            Press::OutsideImage
        );
        assert_eq!(lightbox.view, ZoomedView::default());
    }

    #[test]
    fn a_press_beside_an_image_narrower_than_the_stage_is_outside_it() {
        let mut square = shown_in(stage(), 300, 300);

        assert_eq!(
            square.press(point(px(150.), px(150.)), false),
            Press::OutsideImage
        );
        assert_eq!(
            square.press(point(px(250.), px(150.)), false),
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
            lightbox.press(point(px(300.), px(150.)), false),
            Press::OutsideImage
        );
    }

    #[test]
    fn the_zoom_tool_zooms_in_on_a_click_and_out_on_an_option_click() {
        let mut lightbox = filling_the_stage();
        lightbox.choose(LightboxTool::Zoom);
        let at_quarter = point(px(200.), px(100.));

        assert_eq!(lightbox.press(at_quarter, false), Press::OnImage);
        let mut expected = ZoomedView::default();
        expected.zoom_at(point(0.25, 0.25), 2.);
        assert_eq!(lightbox.view, expected);

        lightbox.press(at_quarter, true);
        assert_eq!(lightbox.view, ZoomedView::default());
    }

    #[test]
    fn the_pan_tool_moves_a_zoomed_image_by_the_drag_as_a_share_of_the_fitted_image() {
        let mut lightbox = filling_the_stage();
        lightbox.view.zoom_at(point(0.5, 0.5), 4.);
        let before = lightbox.view.offset();
        lightbox.choose(LightboxTool::Pan);

        lightbox.press(point(px(300.), px(150.)), false);
        assert!(lightbox.drag_to(point(px(400.), px(100.))));
        lightbox.release();

        let after = lightbox.view.offset();
        assert_eq!((after.x - before.x, after.y - before.y), (0.25, -0.25));
        assert!(!lightbox.drag_to(point(px(450.), px(100.))));
    }

    #[test]
    fn the_region_tool_leaves_the_view_alone() {
        let mut lightbox = filling_the_stage();
        lightbox.view.zoom_at(point(0.5, 0.5), 2.);
        let before = lightbox.view;

        assert_eq!(
            lightbox.press(point(px(300.), px(150.)), false),
            Press::OnImage
        );
        assert!(!lightbox.drag_to(point(px(350.), px(150.))));
        assert_eq!(lightbox.view, before);
    }
}
