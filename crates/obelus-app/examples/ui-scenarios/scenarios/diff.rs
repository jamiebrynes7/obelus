use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{ElementId, MouseButton, Role};
use obelus_protocol::NewSession;
use obelus_protocol::test_support::review_filing;

use crate::harness::Harness;
use crate::scenarios::Scenario;

const SOCKET_PATCH: &str = include_str!("../../../tests/fixtures/socket.patch");

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "open-review-session",
        run: open_review_session,
    },
    Scenario {
        name: "diff-line-comments",
        run: diff_line_comments,
    },
    Scenario {
        name: "diff-blank-comment",
        run: diff_blank_comment,
    },
    Scenario {
        name: "split-diff-line-comments",
        run: split_diff_line_comments,
    },
    Scenario {
        name: "diff-line-hovered",
        run: diff_line_hovered,
    },
    Scenario {
        name: "diff-lines-being-picked",
        run: diff_lines_being_picked,
    },
];

fn open_review_session(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Tighten socket error handling", "/repos/beta"),
        snapshot: SOCKET_PATCH.to_owned(),
        description: None,
    })?;
    harness.wait_until("the session is listed", |window, _| {
        window.find_all_by_role(Role::ListItem).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })?;
    harness.wait_until("the diff is shown", |window, _| {
        window.try_find_by_label("Collapse src/socket.rs").is_some()
    })
}

fn diff_line_comments(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_session(harness)?;
    comment_on(harness, "old", 3, 4, 0, "Keep the panic message.")?;
    save_comment(harness, 0)?;
    comment_on(
        harness,
        "new",
        3,
        6,
        1,
        "Return the error rather than logging it here.",
    )
}

fn diff_blank_comment(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_session(harness)?;
    open_comment(harness, "new", 3, 6, 0)
}

fn split_diff_line_comments(harness: &mut Harness) -> anyhow::Result<()> {
    diff_line_comments(harness)?;
    harness.update_window(|window, cx| window.click("split-diff", cx))?;
    harness.wait_until("the diff is shown in split mode", |window, _| {
        window
            .within(("old", 0usize))
            .try_find(("line", 0usize))
            .is_some()
    })
}

fn diff_line_hovered(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_session(harness)?;
    harness.update_window(|window, cx| {
        let line = window
            .within(("new", 4usize))
            .find("source")
            .bounds()
            .center();
        window.pointer_move(line, None, cx);
    })?;
    harness.wait_until("a frame is rendered with the line hovered", |_, _| true)
}

fn diff_lines_being_picked(harness: &mut Harness) -> anyhow::Result<()> {
    diff_line_hovered(harness)?;
    harness.update_window(|window, cx| {
        let start_comment = window
            .within(("new", 4usize))
            .find("start-comment")
            .bounds()
            .center();
        let last_line = window
            .within(("new", 6usize))
            .find("source")
            .bounds()
            .center();
        window.pointer_down(start_comment, MouseButton::Left, cx);
        window.pointer_move(last_line, Some(MouseButton::Left), cx);
    })?;
    harness.wait_until("a frame is rendered mid-pick", |_, _| true)
}

fn comment_on(
    harness: &mut Harness,
    side: &'static str,
    first: usize,
    last: usize,
    annotation: usize,
    comment: &str,
) -> anyhow::Result<()> {
    open_comment(harness, side, first, last, annotation)?;
    let scope = ElementId::from(("annotation", annotation));
    harness.update_window(|window, cx| {
        window.within(scope.clone()).click("annotation-comment", cx);
        window.input(comment, cx);
    })?;
    harness.wait_until("a frame is rendered after typing the comment", |_, _| true)
}

fn open_comment(
    harness: &mut Harness,
    side: &'static str,
    first: usize,
    last: usize,
    annotation: usize,
) -> anyhow::Result<()> {
    let gutter = format!("{side}-gutter");
    harness.update_window(|window, cx| {
        let from = window
            .within((side, first))
            .within(gutter.clone())
            .find(("line", first))
            .bounds()
            .center();
        let to = window
            .within((side, last))
            .within(gutter.clone())
            .find(("line", last))
            .bounds()
            .center();
        window.drag(from, to, cx);
    })?;
    let scope = ElementId::from(("annotation", annotation));
    harness.wait_until("the comment box is shown", |window, _| {
        window
            .find_all("annotation-comment")
            .iter()
            .any(|comment_box| comment_box.path().contains(&scope))
    })
}

fn save_comment(harness: &mut Harness, annotation: usize) -> anyhow::Result<()> {
    let scope = ElementId::from(("annotation", annotation));
    harness.update_window(|window, cx| {
        window.within(scope.clone()).click("save-annotation", cx);
    })?;
    harness.wait_until("the comment is saved", |window, _| {
        window
            .find_all("saved-comment")
            .iter()
            .any(|saved| saved.path().contains(&scope))
    })
}
