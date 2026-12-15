use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, Pixels, Point, point, px};

use obelus_app::test_support::AnnotationId;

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
        name: "lightbox-with-a-saved-region-near-the-bottom",
        run: lightbox_with_a_saved_region_near_the_bottom,
    },
    Scenario {
        name: "lightbox-with-a-saved-region-across-the-image",
        run: lightbox_with_a_saved_region_across_the_image,
    },
    Scenario {
        name: "lightbox-zoomed-away-from-a-region",
        run: lightbox_zoomed_away_from_a_region,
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
    comment_on_region(
        harness,
        (0.02, 0.1),
        (0.3, 0.55),
        "The repository groups crowd the sidebar; collapse the ones without pending sessions.",
    )
}

fn comment_on_region(
    harness: &mut Harness,
    from: (f32, f32),
    to: (f32, f32),
    comment: &str,
) -> anyhow::Result<()> {
    open_lightbox(harness)?;
    harness.update_window(|window, cx| {
        let image = window.find("lightbox-zoomed").bounds();
        window.drag(
            share_of(image, from.0, from.1),
            share_of(image, to.0, to.1),
            cx,
        );
    })?;
    harness.wait_until("the region's comment box is open", |window, _| {
        window.try_find("annotation-comment").is_some()
    })?;
    harness.update_window(|window, cx| {
        window
            .within(AnnotationId::Drafted(0))
            .click("annotation-comment", cx);
        window.input(comment, cx);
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
            .within(AnnotationId::Drafted(0))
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

fn lightbox_with_a_saved_region_near_the_bottom(harness: &mut Harness) -> anyhow::Result<()> {
    comment_on_region(
        harness,
        (0.4, 0.88),
        (0.7, 0.98),
        "The footer's counts sit too close to the edge. Give them the same inset as the session list, let the counts wrap rather than truncate once the window is narrow, and keep the pending count first so it reads before the totals. The divider above them can go: the inset alone separates them from the list.",
    )?;
    harness.update_window(|window, cx| {
        window
            .within(AnnotationId::Drafted(0))
            .click("save-annotation", cx)
    })?;
    harness.wait_until(
        "the region's saved comment is shown whole on the stage",
        |window, _| {
            let stage = window.find("lightbox-stage").bounds();
            window
                .within("lightbox")
                .try_find("saved-comment")
                .is_some_and(|_| {
                    let card = window
                        .within("lightbox")
                        .find(AnnotationId::Drafted(0))
                        .bounds();
                    card.bottom() <= stage.bottom() && card.top() >= stage.top()
                })
        },
    )
}

fn lightbox_with_a_saved_region_across_the_image(harness: &mut Harness) -> anyhow::Result<()> {
    comment_on_region(
        harness,
        (0.02, 0.08),
        (0.98, 0.3),
        "The header and the first rows read as one block; separate them.",
    )?;
    harness.update_window(|window, cx| {
        window
            .within(AnnotationId::Drafted(0))
            .click("save-annotation", cx)
    })?;
    harness.wait_until(
        "the region's saved comment is shown on the stage",
        |window, _| {
            window
                .within("lightbox")
                .try_find("saved-comment")
                .is_some()
        },
    )
}

fn lightbox_zoomed_away_from_a_region(harness: &mut Harness) -> anyhow::Result<()> {
    save_the_sidebar_comment(harness)?;
    harness.update_window(|window, cx| {
        let stage = window.find("lightbox-stage").bounds();
        let image = window.find("lightbox-zoomed").bounds();
        let right_edge = share_of(image, 0.95, 0.5);
        let offset = point(right_edge.x - stage.origin.x, right_edge.y - stage.origin.y);
        window.click("lightbox-zoom", cx);
        window.click_at("lightbox-stage", offset, cx);
        window.click_at("lightbox-stage", offset, cx);
    })?;
    harness.wait_until(
        "the image is zoomed past the stage and the region's card is hidden",
        |window, _| {
            let stage = window.find("lightbox-stage").bounds();
            window.find("lightbox-zoomed").bounds().size.width > stage.size.width
                && window
                    .within("lightbox")
                    .try_find("saved-comment")
                    .is_none()
        },
    )
}

fn doc_image_with_a_region_comment(harness: &mut Harness) -> anyhow::Result<()> {
    save_the_sidebar_comment(harness)?;
    harness.update_window(|window, cx| window.click("close-lightbox", cx))?;
    harness.wait_until("the region is outlined on the inline image", |window, _| {
        window.try_find("lightbox").is_none()
            && window.try_find(("image-region", 0usize)).is_some()
            && window.try_find(AnnotationId::Drafted(0)).is_some()
    })
}
