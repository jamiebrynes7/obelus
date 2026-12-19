use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{ElementId, MouseButton};
use obelus_app::test_support::{AnnotationId, listed_titles};
use obelus_protocol::NewSession;
use obelus_protocol::test_support::review_filing;

use crate::harness::Harness;
use crate::scenarios::Scenario;

const SOCKET_PATCH: &str = include_str!("../../../tests/fixtures/socket.patch");
const MAX_TABS_TO_COMMENT_ON_SELECTION: usize = 8;
const SYNTAX_ROLES_PATCH: &str = include_str!("../../../tests/fixtures/syntax-roles.patch");

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "open-review-session",
        run: open_review_session,
    },
    Scenario {
        name: "diff-syntax-roles",
        run: diff_syntax_roles,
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
    Scenario {
        name: "diff-lines-selected-from-the-keyboard",
        run: diff_lines_selected_from_the_keyboard,
    },
    Scenario {
        name: "diff-lines-commented-across-sides",
        run: diff_lines_commented_across_sides,
    },
    Scenario {
        name: "split-diff-lines-selected",
        run: split_diff_lines_selected,
    },
];

pub fn open_review_session(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_of(
        harness,
        "Tighten socket error handling",
        SOCKET_PATCH,
        "src/socket.rs",
    )
}

fn open_review_of(
    harness: &mut Harness,
    title: &str,
    patch: &str,
    first_file: &str,
) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing(title, "/repos/beta"),
        snapshot: patch.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.wait_until("the session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })?;
    let collapse_label = format!("Collapse {first_file}");
    harness.wait_until("the diff is shown", |window, _| {
        window.try_find_by_label(&collapse_label).is_some()
    })
}

fn diff_syntax_roles(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_of(
        harness,
        "Tune retry limits",
        SYNTAX_ROLES_PATCH,
        "src/limits.rs",
    )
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

fn diff_lines_selected_from_the_keyboard(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_session(harness)?;
    harness.update_window(|window, cx| {
        window.within(("new", 0usize)).click("source", cx);
        for _ in 0..3 {
            window.press("shift-down", cx);
        }
    })?;
    harness.wait_until("the selection offers a comment", |window, _| {
        window
            .within(("new", 2usize))
            .try_find("comment-on-line-selection")
            .is_some()
    })?;
    harness.update_window(|window, cx| {
        for _ in 0..MAX_TABS_TO_COMMENT_ON_SELECTION {
            if window.find("comment-on-line-selection").focused() == Some(true) {
                break;
            }
            window.press("tab", cx);
        }
    })?;
    harness.wait_until(
        "the comment-on-line-selection button has focus",
        |window, _| window.find("comment-on-line-selection").focused() == Some(true),
    )
}

fn diff_lines_commented_across_sides(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_session(harness)?;
    drag_line_numbers(harness, ("old", 3), ("new", 6))?;
    wait_for_comment_box(harness, 0)
}

fn split_diff_lines_selected(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_session(harness)?;
    harness.update_window(|window, cx| window.click("split-diff", cx))?;
    harness.wait_until("the diff is shown in split mode", |window, _| {
        window
            .within(("old", 0usize))
            .try_find(("line", 0usize))
            .is_some()
    })?;
    drag_line_numbers(harness, ("new", 1), ("new", 6))?;
    wait_for_comment_box(harness, 0)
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
    let scope = ElementId::from(AnnotationId::Drafted(annotation));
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
    drag_line_numbers(harness, (side, first), (side, last))?;
    wait_for_comment_box(harness, annotation)
}

fn drag_line_numbers(
    harness: &mut Harness,
    from: (&'static str, usize),
    to: (&'static str, usize),
) -> anyhow::Result<()> {
    harness.update_window(|window, cx| {
        let mut line_number = |(side, line): (&'static str, usize)| {
            window
                .within((side, line))
                .within(format!("{side}-gutter"))
                .find(("line", line))
                .bounds()
                .center()
        };
        let (from, to) = (line_number(from), line_number(to));
        window.drag(from, to, cx);
    })
}

fn wait_for_comment_box(harness: &mut Harness, annotation: usize) -> anyhow::Result<()> {
    let scope = ElementId::from(AnnotationId::Drafted(annotation));
    harness.wait_until("the comment box is shown", |window, _| {
        window
            .find_all("annotation-comment")
            .iter()
            .any(|comment_box| comment_box.path().contains(&scope))
    })
}

fn save_comment(harness: &mut Harness, annotation: usize) -> anyhow::Result<()> {
    let scope = ElementId::from(AnnotationId::Drafted(annotation));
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
