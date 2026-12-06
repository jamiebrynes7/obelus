use gpui_kit::test::TestWindowExt;
use gpui_kit::{point, px};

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
