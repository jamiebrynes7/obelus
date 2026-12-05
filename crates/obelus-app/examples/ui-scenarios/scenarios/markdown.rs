use gpui_kit::ElementId;
use gpui_kit::test::TestWindowExt;
use obelus_app::test_support::listed_titles;
use obelus_protocol::NewSession;
use obelus_protocol::test_support::annotate_filing;

use crate::harness::Harness;
use crate::scenarios::Scenario;

const EVERY_BLOCK: &str = include_str!("../../../tests/fixtures/every-block.md");
const PARAGRAPH: usize = 1;
const CODE: usize = 4;

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "doc-block-hovered",
        run: doc_block_hovered,
    },
    Scenario {
        name: "doc-block-comments",
        run: doc_block_comments,
    },
];

fn open_doc(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: annotate_filing("Draft the release plan", "/repos/alpha"),
        snapshot: EVERY_BLOCK.to_owned(),
        description: None,
    })?;
    harness.wait_until("the session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })?;
    harness.wait_until("the doc is shown", |window, _| {
        window.try_find(("block", 0usize)).is_some()
    })
}

fn doc_block_hovered(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    harness.update_window(|window, cx| window.hover(("block", PARAGRAPH), cx))?;
    harness.wait_until("a frame is rendered with the block hovered", |_, _| true)
}

fn doc_block_comments(harness: &mut Harness) -> anyhow::Result<()> {
    open_doc(harness)?;
    comment_on(harness, PARAGRAPH, 0, "Say why the queue comes first.")?;
    let saved = ElementId::from(("annotation", 0usize));
    harness.update_window(|window, cx| {
        window.within(saved.clone()).click("save-annotation", cx);
    })?;
    harness.wait_until("the comment is saved", |window, _| {
        window
            .find_all("saved-comment")
            .iter()
            .any(|comment| comment.path().contains(&saved))
    })?;
    comment_on(harness, CODE, 1, "Pin the edition.")
}

fn comment_on(
    harness: &mut Harness,
    block: usize,
    annotation: usize,
    comment: &str,
) -> anyhow::Result<()> {
    let scope = ElementId::from(("annotation", annotation));
    harness.update_window(|window, cx| window.click(("block", block), cx))?;
    harness.wait_until("the comment box is shown", |window, _| {
        window
            .within(scope.clone())
            .try_find("annotation-comment")
            .is_some()
    })?;
    harness.update_window(|window, cx| {
        window.within(scope.clone()).click("annotation-comment", cx);
        window.input(comment, cx);
    })?;
    harness.wait_until("a frame is rendered after typing the comment", |_, _| true)
}
