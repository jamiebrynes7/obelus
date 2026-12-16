use std::sync::Arc;

use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Hsla, Image, ImageFormat, ImageSource, IntoElement,
    MouseButton, MouseDownEvent, ParentElement, Pixels, Role, SharedString, Styled, StyledImage,
    TestSupportExt, Window, div, img, prelude::*, px,
};
use obelus_protocol::{
    AttachmentData, AttachmentDetails, AttachmentKind, ImageEncoding, PixelRegion,
};

use crate::content::{DocImage, DocRef};
use crate::ui::QueueWindow;
use crate::ui::image_regions::{OutlinedRegions, fractions_of, region_outline};

const UNDECODABLE: &str = "the image could not be decoded";

#[derive(Debug, Clone)]
pub enum ImageLoad {
    Loading,
    Loaded(Arc<Image>),
    Unavailable(SharedString),
}

impl ImageLoad {
    pub fn of(fetched: anyhow::Result<(AttachmentKind, AttachmentData)>) -> Self {
        let (kind, data) = match fetched {
            Ok(fetched) => fetched,
            Err(error) => return Self::Unavailable(format!("failed to load: {error}").into()),
        };
        let AttachmentKind::Image = kind;
        let bytes = data.into_bytes();
        match ImageEncoding::of(&bytes) {
            Ok(encoding) => Self::Loaded(Arc::new(Image::from_bytes(format_of(encoding), bytes))),
            Err(error) => Self::Unavailable(error.to_string().into()),
        }
    }
}

fn format_of(encoding: ImageEncoding) -> ImageFormat {
    match encoding {
        ImageEncoding::Png => ImageFormat::Png,
        ImageEncoding::Jpeg => ImageFormat::Jpeg,
        ImageEncoding::Gif => ImageFormat::Gif,
        ImageEncoding::Webp => ImageFormat::Webp,
    }
}

pub fn natural_width(pixel_width: u32, scale_factor: f32) -> Pixels {
    px(pixel_width as f32 / scale_factor)
}

pub struct DrawnImage<'a> {
    pub image: &'a DocImage,
    pub in_doc_order: usize,
    pub details: AttachmentDetails,
    pub load: &'a ImageLoad,
}

pub fn drawn_image_row<'a>(
    doc_ref: DocRef,
    images: impl IntoIterator<Item = DrawnImage<'a>>,
    outlined: &OutlinedRegions,
    scale_factor: f32,
    cx: &Context<QueueWindow>,
) -> Div {
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .gap_2()
        .children(images.into_iter().enumerate().map(|(index, drawn)| {
            let regions = outlined.on(doc_ref.block, &drawn.image.name).collect();
            drawn_image(index, drawn, regions, scale_factor, cx)
        }))
}

fn drawn_image(
    index: usize,
    drawn: DrawnImage<'_>,
    regions: Vec<PixelRegion>,
    scale_factor: f32,
    cx: &Context<QueueWindow>,
) -> AnyElement {
    let drawn_details = drawn.details;
    let AttachmentDetails::Image { width, height } = drawn.details;
    let theme = cx.theme();
    let placeholder = theme.muted;
    let quiet = theme.muted_foreground;
    let alt = SharedString::from(drawn.image.alt.clone());
    let frame = div()
        .id(("drawn-image", index))
        .role(Role::Image)
        .test_support()
        .aria_label(alt.clone())
        .flex_none()
        .w(natural_width(width.get(), scale_factor))
        .max_w_full()
        .aspect_ratio(width.get() as f32 / height.get() as f32)
        .rounded_sm()
        .overflow_hidden();
    match drawn.load {
        ImageLoad::Loading => frame
            .child(
                div()
                    .id("image-loading")
                    .test_support()
                    .size_full()
                    .bg(placeholder),
            )
            .into_any_element(),
        ImageLoad::Unavailable(error) => frame
            .child(unavailable(&alt, error, placeholder, quiet))
            .into_any_element(),
        ImageLoad::Loaded(image) => {
            let fallback_alt = alt.clone();
            let in_doc_order = drawn.in_doc_order;
            let frame = frame
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, keep_focus_for_the_lightbox_to_return_to)
                .on_click(
                    cx.listener(move |queue_window, _: &ClickEvent, window, cx| {
                        cx.stop_propagation();
                        queue_window.open_lightbox(in_doc_order, window, cx)
                    }),
                );
            let drawn = img(ImageSource::Image(Arc::clone(image)))
                .size_full()
                .with_loading(move || {
                    div()
                        .id("image-decoding")
                        .test_support()
                        .size_full()
                        .bg(placeholder)
                        .into_any_element()
                })
                .with_fallback(move || unavailable(&fallback_alt, UNDECODABLE, placeholder, quiet));
            frame
                .relative()
                .child(
                    div()
                        .id("image-shown")
                        .test_support()
                        .size_full()
                        .child(drawn),
                )
                .children(regions.into_iter().enumerate().map(|(index, region)| {
                    region_outline(fractions_of(region, drawn_details), cx)
                        .id(("image-region", index))
                        .test_support()
                }))
                .into_any_element()
        }
    }
}

fn keep_focus_for_the_lightbox_to_return_to(_: &MouseDownEvent, window: &mut Window, _: &mut App) {
    window.prevent_default();
}

fn unavailable(alt: &str, error: &str, background: Hsla, foreground: Hsla) -> AnyElement {
    div()
        .id("image-unavailable")
        .role(Role::Alert)
        .test_support()
        .aria_label(SharedString::from(format!("{alt}: {error}")))
        .size_full()
        .p_3()
        .flex()
        .flex_col()
        .justify_center()
        .items_center()
        .gap_1()
        .bg(background)
        .text_color(foreground)
        .text_sm()
        .child(
            div()
                .text_center()
                .child(SharedString::from(alt.to_owned())),
        )
        .child(
            div()
                .text_center()
                .text_xs()
                .child(SharedString::from(error.to_owned())),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use anyhow::anyhow;
    use obelus_protocol::test_support::png_header;

    use super::*;

    #[test]
    fn an_image_is_shown_at_its_pixel_width_divided_by_the_scale_factor() {
        assert_eq!(natural_width(1200, 2.), px(600.));
        assert_eq!(natural_width(1200, 1.), px(1200.));
        assert_eq!(natural_width(900, 1.5), px(600.));
        assert_eq!(natural_width(1, 2.), px(0.5));
    }

    #[test]
    fn fetched_image_bytes_load_in_their_encoding() {
        let loaded = ImageLoad::of(Ok((
            AttachmentKind::Image,
            AttachmentData::new(png_header(4, 3)),
        )));

        let ImageLoad::Loaded(image) = loaded else {
            panic!("expected the image to load, got {loaded:?}");
        };
        assert_eq!(image.format, ImageFormat::Png);
    }

    #[test]
    fn a_failed_fetch_or_unrecognised_bytes_leave_the_image_unavailable_with_the_reason() {
        let failed = ImageLoad::of(Err(anyhow!("obelusd closed the connection")));
        let unrecognised = ImageLoad::of(Ok((
            AttachmentKind::Image,
            AttachmentData::new(b"<svg/>".to_vec()),
        )));

        assert!(
            matches!(&failed, ImageLoad::Unavailable(reason) if reason.contains("obelusd closed the connection")),
            "{failed:?}"
        );
        assert!(
            matches!(&unrecognised, ImageLoad::Unavailable(reason) if reason.contains("unsupported format")),
            "{unrecognised:?}"
        );
    }
}
