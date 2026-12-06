use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Bounds, Div, Point, Styled, div, point, relative, size};
use obelus_protocol::{AttachmentDetails, ImageRegion, PixelRegion};

#[derive(Debug, Default)]
pub struct OutlinedRegions<'a> {
    regions: Vec<(usize, &'a ImageRegion)>,
}

impl<'a> OutlinedRegions<'a> {
    pub fn of(regions: impl IntoIterator<Item = (usize, &'a ImageRegion)>) -> Self {
        Self {
            regions: regions.into_iter().collect(),
        }
    }

    pub fn on<'s>(
        &'s self,
        block: usize,
        image: &'s str,
    ) -> impl Iterator<Item = PixelRegion> + 's {
        self.regions
            .iter()
            .filter_map(move |(holding, region)| region_on(*holding, region, block, image))
    }
}

pub fn region_on(
    holding: usize,
    region: &ImageRegion,
    block: usize,
    image: &str,
) -> Option<PixelRegion> {
    (holding == block && region.image == image).then_some(region.region)
}

pub fn fractions_of(region: PixelRegion, details: AttachmentDetails) -> Bounds<f32> {
    let AttachmentDetails::Image { width, height } = details;
    let [x, y, region_width, region_height] = <[u32; 4]>::from(region).map(|pixels| pixels as f32);
    let (width, height) = (width as f32, height as f32);
    Bounds::new(
        point(x / width, y / height),
        size(region_width / width, region_height / height),
    )
}

pub fn pixel_region_of(
    from: Point<f32>,
    to: Point<f32>,
    details: AttachmentDetails,
) -> Option<PixelRegion> {
    let AttachmentDetails::Image { width, height } = details;
    let (x, region_width) = pixel_span(from.x, to.x, width)?;
    let (y, region_height) = pixel_span(from.y, to.y, height)?;
    PixelRegion::try_from([x, y, region_width, region_height]).ok()
}

fn pixel_span(from: f32, to: f32, extent: u32) -> Option<(u32, u32)> {
    let last = extent.checked_sub(1)?;
    let scaled = |fraction: f32| fraction * extent as f32;
    let start = (scaled(from.min(to)).floor() as u32).min(last);
    let end = (scaled(from.max(to)).ceil() as u32).clamp(start + 1, extent);
    Some((start, end - start))
}

pub fn region_outline(fractions: Bounds<f32>, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .absolute()
        .left(relative(fractions.origin.x))
        .top(relative(fractions.origin.y))
        .w(relative(fractions.size.width))
        .h(relative(fractions.size.height))
        .border_2()
        .border_color(theme.info)
        .bg(theme.info.opacity(0.12))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image_region(image: &str, region: [u32; 4]) -> ImageRegion {
        ImageRegion {
            image: image.to_owned(),
            region: PixelRegion::try_from(region).unwrap(),
        }
    }

    #[test]
    fn a_region_is_outlined_only_on_its_image_in_its_block() {
        let queue = image_region("queue.png", [1, 2, 3, 4]);
        let other_block = image_region("queue.png", [5, 6, 7, 8]);
        let other_image = image_region("logo.png", [1, 1, 1, 1]);
        let outlined = OutlinedRegions::of([(2, &queue), (4, &other_block), (2, &other_image)]);

        assert_eq!(
            outlined.on(2, "queue.png").collect::<Vec<_>>(),
            [queue.region]
        );
    }

    #[test]
    fn a_pixel_span_covers_every_pixel_the_drag_touches_and_at_least_one() {
        assert_eq!(pixel_span(0.12, 0.38, 100), Some((12, 26)));
        assert_eq!(pixel_span(0.125, 0.125, 100), Some((12, 1)));
        assert_eq!(pixel_span(0.5, 0.5, 10), Some((5, 1)));
        assert_eq!(pixel_span(1., 1., 10), Some((9, 1)));
        assert_eq!(pixel_span(0., 1., 10), Some((0, 10)));
        assert_eq!(pixel_span(0., 1., 0), None);
    }

    #[test]
    fn a_region_is_a_share_of_its_image_whatever_size_it_is_drawn_at() {
        let fractions = fractions_of(
            PixelRegion::try_from([400, 150, 200, 300]).unwrap(),
            AttachmentDetails::Image {
                width: 800,
                height: 600,
            },
        );

        assert_eq!(fractions, Bounds::new(point(0.5, 0.25), size(0.25, 0.5)));
    }
}
