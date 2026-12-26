use std::num::NonZeroU32;

use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Bounds, Div, Point, Styled, div, point, relative, size};
use obelus_protocol::{Annotation, AttachmentDetails, ImageRegion, PixelRegion};

use crate::content::AnnotatedDoc;
use crate::ui::annotation::DocAnchor;

#[derive(Debug, Default)]
pub struct OutlinedRegions {
    regions: Vec<(usize, ImageRegion)>,
}

impl OutlinedRegions {
    pub fn of<'a>(regions: impl IntoIterator<Item = (usize, &'a ImageRegion)>) -> Self {
        Self {
            regions: regions
                .into_iter()
                .map(|(block, region)| (block, region.clone()))
                .collect(),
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedRegion<'a> {
    pub index: usize,
    pub anchor: DocAnchor,
    pub comment: &'a str,
}

impl<'a> RecordedRegion<'a> {
    pub fn all_in(annotated: &AnnotatedDoc, recorded: &'a [Annotation]) -> Vec<Self> {
        recorded
            .iter()
            .enumerate()
            .filter_map(|(index, annotation)| {
                let anchor = DocAnchor::of_recorded(annotation, &annotated.doc, &annotated.path)?;
                anchor.image_region()?;
                Some(Self {
                    index,
                    anchor,
                    comment: &annotation.comment,
                })
            })
            .collect()
    }

    pub fn outlined(&self) -> (usize, &ImageRegion) {
        (
            self.anchor.block(),
            self.anchor
                .image_region()
                .expect("a recorded region is anchored on an image region"),
        )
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
    let (width, height) = (width.get() as f32, height.get() as f32);
    Bounds::new(
        point(x / width, y / height),
        size(region_width / width, region_height / height),
    )
}

pub fn pixel_region_of(
    from: Point<f32>,
    to: Point<f32>,
    details: AttachmentDetails,
) -> PixelRegion {
    let AttachmentDetails::Image { width, height } = details;
    let (x, region_width) = pixel_span(from.x, to.x, width);
    let (y, region_height) = pixel_span(from.y, to.y, height);
    PixelRegion::new(x, y, region_width, region_height)
}

fn pixel_span(from: f32, to: f32, extent: NonZeroU32) -> (u32, NonZeroU32) {
    let last = extent.get() - 1;
    let scaled = |fraction: f32| fraction * extent.get() as f32;
    let first_covered = (scaled(from.min(to)).floor() as u32).min(last);
    let last_covered = (scaled(from.max(to)).ceil() as u32)
        .saturating_sub(1)
        .clamp(first_covered, last);
    let length = NonZeroU32::MIN.saturating_add(last_covered - first_covered);
    (first_covered, length)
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
    use std::collections::HashMap;
    use std::path::PathBuf;

    use obelus_protocol::test_support::{file_lines, image_details};
    use obelus_protocol::{Anchor, FileSpan};

    use super::*;
    use crate::content::MarkdownDoc;

    fn recorded(anchor: Anchor, comment: &str) -> Annotation {
        Annotation {
            anchor,
            quote: String::new(),
            comment: comment.to_owned(),
        }
    }

    #[test]
    fn a_decisions_image_regions_are_found_on_the_blocks_holding_their_images() {
        let annotated = AnnotatedDoc {
            path: PathBuf::from("/repos/alpha/doc.md"),
            doc: MarkdownDoc::parse("# Queue\n\n![the queue](queue.png)\n\nShip it.\n"),
            attachments: HashMap::new(),
        };
        let sidebar = image_region("queue.png", [0, 0, 10, 10]);
        let on_region = |lines: (u32, u32), region: &ImageRegion| {
            Anchor::File(FileSpan::narrowed_to_image_region(
                file_lines("/repos/alpha/doc.md", lines.0, lines.1),
                region.clone(),
            ))
        };
        let decision = [
            recorded(
                Anchor::File(file_lines("/repos/alpha/doc.md", 5, 5).into()),
                "a line",
            ),
            recorded(on_region((3, 3), &sidebar), "the sidebar"),
            recorded(on_region((4, 4), &sidebar), "matches no block"),
        ];

        let found = RecordedRegion::all_in(&annotated, &decision);

        assert_eq!(
            found
                .iter()
                .map(|region| (region.index, region.outlined(), region.comment))
                .collect::<Vec<_>>(),
            [(1, (1, &sidebar), "the sidebar")]
        );
    }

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
        let span = |from, to, extent| {
            let (start, length) = pixel_span(from, to, NonZeroU32::new(extent).unwrap());
            (start, length.get())
        };

        assert_eq!(span(0.12, 0.38, 100), (12, 26));
        assert_eq!(span(0.125, 0.125, 100), (12, 1));
        assert_eq!(span(0.5, 0.5, 10), (5, 1));
        assert_eq!(span(1., 1., 10), (9, 1));
        assert_eq!(span(0., 1., 10), (0, 10));
        assert_eq!(span(1., 1., 1), (0, 1));
        assert_eq!(span(-0.5, 1.5, 10), (0, 10));
        assert_eq!(span(1.5, 1.5, 10), (9, 1));
    }

    #[test]
    fn a_region_is_a_share_of_its_image_whatever_size_it_is_drawn_at() {
        let fractions = fractions_of(
            PixelRegion::try_from([400, 150, 200, 300]).unwrap(),
            image_details(800, 600),
        );

        assert_eq!(fractions, Bounds::new(point(0.5, 0.25), size(0.25, 0.5)));
    }
}
