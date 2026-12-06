use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, ElementId, Window};
use obelus_app::test_support::listed_titles;
use obelus_protocol::test_support::{annotate_filing, png_header};

use crate::harness::Harness;
use crate::scenarios::Scenario;

pub const QUEUE_MOCK: &[u8] = include_bytes!("../../../tests/fixtures/queue-mock.png");
pub const DOC_WITH_A_SCREENSHOT: &str = "# Queue redesign\n\nThe sidebar now groups sessions by repository, and the open session stays highlighted.\n\n![The queue window after the redesign](shots/queue.png)\n\nThe content pane keeps its reading width.\n";
const SCREENSHOTS_IN_A_TABLE: &str = "# Before and after\n\n| Before | After |\n| --- | --- |\n| ![The old queue](shots/old.png) | ![The new queue](shots/new.png) |\n| Flat list | Grouped by repository |\n";
const AN_IMAGE_IN_A_SENTENCE: &str = "# Queue redesign\n\nThe queue now reads like this: ![the queue after the redesign](shots/queue.png), with each repository grouped. See the [design notes](https://example.com/notes) for why.\n\nThe content pane keeps its reading width.\n";
const IMAGES_THAT_CANNOT_BE_SHOWN: &str = "# Images that cannot be shown\n\n![A screenshot whose bytes do not decode](shots/broken.png)\n\nA remote image: ![The project logo](https://example.com/logo.png)\n";

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "doc-inline-image",
        run: doc_drawn_image,
    },
    Scenario {
        name: "doc-images-in-a-table",
        run: doc_images_in_a_table,
    },
    Scenario {
        name: "doc-image-in-a-sentence",
        run: doc_image_in_a_sentence,
    },
    Scenario {
        name: "doc-images-that-cannot-be-shown",
        run: doc_images_that_cannot_be_shown,
    },
];

pub fn open(harness: &mut Harness, doc: &str, images: &[(&str, &[u8])]) -> anyhow::Result<()> {
    let id = harness.file_doc_with_images(
        annotate_filing("Redesign the queue", "/repos/alpha"),
        doc,
        images,
    )?;
    harness.wait_until("the session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })?;
    harness.wait_until("the doc is shown", |window, _| {
        window.try_find(("block", 0usize)).is_some()
    })?;
    harness.update_window(|window, cx| window.click("sidebar-toggle", cx))?;
    harness.wait_until("the sidebar is hidden", |window, _| {
        listed_titles(window).is_empty()
    })
}

fn images_settled(window: &mut Window, _: &mut App) -> bool {
    window.find_all("image-loading").is_empty() && window.find_all("image-decoding").is_empty()
}

pub fn wait_for_shown_images(harness: &mut Harness) -> anyhow::Result<()> {
    harness.wait_until("the images are shown", |window, cx| {
        images_settled(window, cx) && !window.find_all("image-shown").is_empty()
    })
}

fn doc_drawn_image(harness: &mut Harness) -> anyhow::Result<()> {
    open(
        harness,
        DOC_WITH_A_SCREENSHOT,
        &[("shots/queue.png", QUEUE_MOCK)],
    )?;
    wait_for_shown_images(harness)
}

fn doc_images_in_a_table(harness: &mut Harness) -> anyhow::Result<()> {
    open(
        harness,
        SCREENSHOTS_IN_A_TABLE,
        &[("shots/old.png", QUEUE_MOCK), ("shots/new.png", QUEUE_MOCK)],
    )?;
    wait_for_shown_images(harness)
}

fn doc_image_in_a_sentence(harness: &mut Harness) -> anyhow::Result<()> {
    open(
        harness,
        AN_IMAGE_IN_A_SENTENCE,
        &[("shots/queue.png", QUEUE_MOCK)],
    )?;
    harness.wait_until(
        "the sentence is shown with its image below it",
        |window, cx| {
            images_settled(window, cx)
                && window
                    .within(("block", 1usize))
                    .try_find(("drawn-image", 0usize))
                    .is_some()
        },
    )
}

fn doc_images_that_cannot_be_shown(harness: &mut Harness) -> anyhow::Result<()> {
    let undecodable = png_header(1200, 720);
    open(
        harness,
        IMAGES_THAT_CANNOT_BE_SHOWN,
        &[("shots/broken.png", &undecodable)],
    )?;
    harness.wait_until("the undecodable image says so", |window, cx| {
        images_settled(window, cx) && !window.find_all("image-unavailable").is_empty()
    })
}
