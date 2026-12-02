use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, ElementId, Pixels, Point, TestAppContext, Window,
};
use obelus_app::Config;
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::{annotate_session, review_filing};
use obelus_protocol::{NewSession, Ruling, SessionId};
use obelusd::test_support::TestDaemon;
use serde_json::json;

const SOCKET_PATCH: &str = include_str!("fixtures/socket.patch");
const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

#[derive(Clone, Copy)]
enum Gutter {
    Old,
    New,
}

impl Gutter {
    fn row(self) -> &'static str {
        match self {
            Self::Old => "old",
            Self::New => "new",
        }
    }

    fn gutter(self) -> &'static str {
        match self {
            Self::Old => "old-gutter",
            Self::New => "new-gutter",
        }
    }
}

#[derive(Clone, Copy)]
struct Line {
    side: Gutter,
    row: (Gutter, usize),
    number: usize,
}

const fn line(side: Gutter, number: usize) -> Line {
    Line {
        side,
        row: (side, number - 1),
        number,
    }
}

const fn context_line(old: usize, new: usize) -> Line {
    Line {
        side: Gutter::Old,
        row: (Gutter::New, new - 1),
        number: old,
    }
}

fn start_reviewing(daemon: &TestDaemon, cx: &mut TestAppContext) -> (AnyWindowHandle, SessionId) {
    let id = Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(NewSession {
            filing: review_filing("Socket errors", "/repos/alpha"),
            snapshot: SOCKET_PATCH.to_owned(),
        })
        .unwrap();
    cx.executor().allow_parking();
    let config = Config {
        home: daemon.home(),
        reconnect_interval: RECONNECT_INTERVAL,
    };
    let window = cx.update(|cx| obelus_app::start(&config, cx)).unwrap();
    wait_until(cx, window, "the session is listed", |window, _| {
        window.try_find_by_label("Socket errors").is_some()
    });
    act(cx, window, |window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    });
    wait_until(cx, window, "the diff's lines are shown", |window, _| {
        window.find_all("source").len() == 13
    });
    (window, id)
}

fn wait_until(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    what: &str,
    mut condition: impl FnMut(&mut Window, &mut App) -> bool,
) {
    let give_up_at = Instant::now() + UI_DEADLINE;
    loop {
        cx.run_until_parked();
        let met = cx
            .update_window(window, |_, window, cx| {
                window.render_frame(cx);
                condition(window, cx)
            })
            .unwrap();
        if met {
            return;
        }
        assert!(
            Instant::now() < give_up_at,
            "timed out waiting until {what}"
        );
        thread::sleep(UI_POLL);
    }
}

fn act(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    action: impl FnOnce(&mut Window, &mut App),
) {
    cx.update_window(window, |_, window, cx| action(window, cx))
        .unwrap();
}

fn line_number(window: &mut Window, line: Line) -> Point<Pixels> {
    let (row_side, row) = line.row;
    window
        .within((row_side.row(), row))
        .within(line.side.gutter())
        .find(("line", line.number - 1))
        .bounds()
        .center()
}

fn select(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    from: Line,
    to: Line,
    annotation: usize,
) {
    act(cx, window, |window, cx| {
        let (from, to) = (line_number(window, from), line_number(window, to));
        window.drag(from, to, cx);
    });
    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, annotation)
    });
}

fn has_comment_box(window: &Window, annotation: usize) -> bool {
    let scope = ElementId::from(("annotation", annotation));
    window
        .find_all("annotation-comment")
        .iter()
        .any(|comment_box| comment_box.path().contains(&scope))
}

fn type_comment(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    annotation: usize,
    comment: &str,
) {
    act(cx, window, |window, cx| {
        window
            .within(("annotation", annotation))
            .click("annotation-comment", cx);
        window.input(comment, cx);
    });
}

fn comment_on(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    from: Line,
    to: Line,
    annotation: usize,
    comment: &str,
) {
    select(cx, window, from, to, annotation);
    type_comment(cx, window, annotation, comment);
}

fn request_changes(cx: &mut TestAppContext, window: AnyWindowHandle) {
    act(cx, window, |window, cx| window.click("request-changes", cx));
    wait_until(cx, window, "the session is decided", |window, _| {
        window.try_find("empty-queue").is_some()
    });
}

fn decision_json(daemon: &TestDaemon, id: &SessionId) -> serde_json::Value {
    let ruling: Ruling =
        Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
            .unwrap()
            .decision(id.clone())
            .unwrap()
            .expect("the session is decided")
            .ruling;
    serde_json::to_value(ruling).unwrap()
}

#[gpui_kit::test]
fn dragging_across_line_numbers_on_each_side_anchors_a_comment_to_that_side(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);

    comment_on(
        cx,
        window,
        line(Gutter::Old, 4),
        line(Gutter::Old, 5),
        0,
        "keep the panic message",
    );
    comment_on(
        cx,
        window,
        line(Gutter::New, 4),
        line(Gutter::New, 7),
        1,
        "return the error instead",
    );
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id),
        json!({
            "decision": "changes_requested",
            "annotations": [
                {
                    "file": "src/socket.rs",
                    "side": "old",
                    "lines": [4, 5],
                    "quote": "pub fn bind(path: &Path) -> UnixListener {\n    UnixListener::bind(path).unwrap()",
                    "comment": "keep the panic message",
                },
                {
                    "file": "src/socket.rs",
                    "side": "new",
                    "lines": [4, 7],
                    "quote": "pub fn bind(path: &Path) -> std::io::Result<UnixListener> {\n    UnixListener::bind(path).inspect_err(|error| {\n        tracing::error!(%error, \"failed to bind the socket\");\n    })",
                    "comment": "return the error instead",
                },
            ],
        })
    );
}

#[gpui_kit::test]
fn dragging_upwards_over_unchanged_lines_anchors_the_old_side_in_order(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);

    comment_on(
        cx,
        window,
        context_line(2, 2),
        context_line(1, 1),
        0,
        "sort these",
    );
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "file": "src/socket.rs",
            "side": "old",
            "lines": [1, 2],
            "quote": "use std::os::unix::net::UnixListener;\nuse std::path::Path;",
            "comment": "sort these",
        }])
    );
}

#[gpui_kit::test]
fn a_drag_that_crosses_to_the_other_side_starts_again_on_that_side(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);

    comment_on(
        cx,
        window,
        line(Gutter::Old, 5),
        line(Gutter::New, 5),
        0,
        "only the new line",
    );
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "file": "src/socket.rs",
            "side": "new",
            "lines": [5, 5],
            "quote": "    UnixListener::bind(path).inspect_err(|error| {",
            "comment": "only the new line",
        }])
    );
}

#[gpui_kit::test]
fn clicking_a_line_number_anchors_a_comment_to_that_line(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);

    comment_on(
        cx,
        window,
        line(Gutter::New, 7),
        line(Gutter::New, 7),
        0,
        "drop the braces",
    );
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "file": "src/socket.rs",
            "side": "new",
            "lines": [7, 7],
            "quote": "    })",
            "comment": "drop the braces",
        }])
    );
}

#[gpui_kit::test]
fn a_blank_comment_box_moves_to_the_next_selection(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    select(cx, window, line(Gutter::New, 4), line(Gutter::New, 4), 0);

    comment_on(
        cx,
        window,
        line(Gutter::Old, 4),
        line(Gutter::Old, 4),
        0,
        "the old signature",
    );
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "file": "src/socket.rs",
            "side": "old",
            "lines": [4, 4],
            "quote": "pub fn bind(path: &Path) -> UnixListener {",
            "comment": "the old signature",
        }])
    );
}

#[gpui_kit::test]
fn a_removed_comment_and_a_blank_one_are_left_out_of_the_decision(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    comment_on(
        cx,
        window,
        line(Gutter::New, 4),
        line(Gutter::New, 4),
        0,
        "never mind",
    );
    comment_on(
        cx,
        window,
        line(Gutter::New, 6),
        line(Gutter::New, 6),
        1,
        "  ",
    );

    act(cx, window, |window, cx| {
        window
            .within(("annotation", 0usize))
            .click("remove-annotation", cx);
    });
    wait_until(cx, window, "the removed comment is gone", |window, _| {
        !has_comment_box(window, 0)
    });
    request_changes(cx, window);

    assert_eq!(decision_json(&daemon, &id)["annotations"], json!([]));
}

#[gpui_kit::test]
fn selecting_lines_from_the_keyboard_opens_no_comment_box(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);

    act(cx, window, |window, cx| {
        window.within(("new", 0usize)).click("source", cx);
        window.press("secondary-a", cx);
        window.press("shift-down", cx);
    });
    cx.run_until_parked();

    act(cx, window, |window, _| {
        assert!(window.find_all("annotation-comment").is_empty());
    });
}

#[gpui_kit::test]
fn comments_stay_with_their_session_while_another_is_open(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    let other =
        Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
            .unwrap()
            .create(annotate_session("Other", "/repos/alpha"))
            .unwrap();
    wait_until(cx, window, "the other session is listed", |window, _| {
        window.try_find_by_label("Other").is_some()
    });
    comment_on(
        cx,
        window,
        line(Gutter::New, 5),
        line(Gutter::New, 5),
        0,
        "kept",
    );

    act(cx, window, |window, cx| {
        window.click(ElementId::Name(other.as_str().to_owned().into()), cx);
    });
    wait_until(cx, window, "the other session is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    });
    act(cx, window, |window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    });
    wait_until(cx, window, "the comment is shown again", |window, _| {
        has_comment_box(window, 0)
    });
    act(cx, window, |window, cx| window.click("request-changes", cx));
    wait_until(cx, window, "the session is decided", |window, _| {
        window.try_find_by_label("Socket errors").is_none()
    });

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "file": "src/socket.rs",
            "side": "new",
            "lines": [5, 5],
            "quote": "    UnixListener::bind(path).inspect_err(|error| {",
            "comment": "kept",
        }])
    );
}
