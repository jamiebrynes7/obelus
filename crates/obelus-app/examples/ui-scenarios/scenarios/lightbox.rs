use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, Pixels, Point, point, px};

use crate::harness::Harness;
use crate::scenarios::Scenario;
use crate::scenarios::drawn_image::{
    DOC_WITH_A_SCREENSHOT, QUEUE_MOCK, open, wait_for_shown_images,
};

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "lightbox-open-on-an-image",
        run: lightbox_open_on_an_image,
    },
    Scenario {
        name: "lightbox-zoomed-in",
        run: lightbox_zoomed_in,
    },
    Scenario {
        name: "lightbox-commenting-on-a-region",
        run: lightbox_commenting_on_a_region,
    },
    Scenario {
        name: "lightbox-with-a-saved-region",
        run: lightbox_with_a_saved_region,
    },
    Scenario {
        name: "doc-image-with-a-region-comment",
        run: doc_image_with_a_region_comment,
    },
];

fn open_lightbox(harness: &mut Harness) -> anyhow::Result<()> {
    open(
        harness,
        DOC_WITH_A_SCREENSHOT,
        &[("shots/queue.png", QUEUE_MOCK)],
    )?;
    wait_for_shown_images(harness)?;
    harness.update_window(|window, cx| window.click(("drawn-image", 0usize), cx))?;
    harness.wait_until("the lightbox shows the image", |window, _| {
        window.try_find("lightbox-zoomed").is_some()
    })
}

fn lightbox_open_on_an_image(harness: &mut Harness) -> anyhow::Result<()> {
    open_lightbox(harness)
}

fn lightbox_zoomed_in(harness: &mut Harness) -> anyhow::Result<()> {
    open_lightbox(harness)?;
    harness.update_window(|window, cx| {
        window.click("lightbox-zoom", cx);
        window.click_at("lightbox-stage", point(px(200.), px(120.)), cx);
        window.click_at("lightbox-stage", point(px(200.), px(120.)), cx);
    })?;
    harness.wait_until("the lightbox is still open", |window, _| {
        window.try_find("lightbox-stage").is_some()
    })
}

fn share_of(bounds: Bounds<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(
        bounds.origin.x + bounds.size.width * x,
        bounds.origin.y + bounds.size.height * y,
    )
}

fn comment_on_the_sidebar(harness: &mut Harness) -> anyhow::Result<()> {
    open_lightbox(harness)?;
    harness.update_window(|window, cx| {
        let image = window.find("lightbox-zoomed").bounds();
        window.drag(share_of(image, 0.02, 0.1), share_of(image, 0.3, 0.55), cx);
    })?;
    harness.wait_until("the region's comment box is open", |window, _| {
        window.try_find("annotation-comment").is_some()
    })?;
    harness.update_window(|window, cx| {
        window
            .within(("annotation", 0usize))
            .click("annotation-comment", cx);
        window.input(
            "The repository groups crowd the sidebar; collapse the ones without pending sessions.",
            cx,
        );
    })
}

fn lightbox_commenting_on_a_region(harness: &mut Harness) -> anyhow::Result<()> {
    comment_on_the_sidebar(harness)?;
    harness.wait_until("the comment is typed beside the region", |window, _| {
        window.try_find("region-being-drawn").is_none()
            && window.try_find("annotation-comment").is_some()
    })
}

fn save_the_sidebar_comment(harness: &mut Harness) -> anyhow::Result<()> {
    comment_on_the_sidebar(harness)?;
    harness.update_window(|window, cx| {
        window
            .within(("annotation", 0usize))
            .click("save-annotation", cx)
    })?;
    harness.wait_until("the region is outlined in the lightbox", |window, _| {
        window
            .within("lightbox")
            .try_find(("image-region", 0usize))
            .is_some()
            && window
                .within("lightbox")
                .try_find("annotation-comment")
                .is_none()
    })
}

fn lightbox_with_a_saved_region(harness: &mut Harness) -> anyhow::Result<()> {
    save_the_sidebar_comment(harness)
}

fn doc_image_with_a_region_comment(harness: &mut Harness) -> anyhow::Result<()> {
    save_the_sidebar_comment(harness)?;
    harness.update_window(|window, cx| window.click("close-lightbox", cx))?;
    harness.wait_until("the region is outlined on the inline image", |window, _| {
        window.try_find("lightbox").is_none()
            && window.try_find(("image-region", 0usize)).is_some()
            && window.try_find(("annotation", 0usize)).is_some()
    })
}
