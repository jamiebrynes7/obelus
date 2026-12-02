use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::component::diff::DiffMode;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, ElementId, Pixels, Point, Role, TestAppContext, Window,
};
use obelus_app::Config;
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::{annotate_session, review_filing};
use obelus_protocol::{NewSession, Ruling, SessionId, Verdict};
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
        is_listed(window, "Socket errors")
    });
    act(cx, window, |window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    });
    wait_until(cx, window, "the diff's lines are shown", |window, _| {
        window.find_all("source").len() == 13
    });
    (window, id)
}

fn is_listed(window: &Window, title: &str) -> bool {
    window
        .find_all_by_role(Role::ListItem)
        .iter()
        .any(|row| row.label() == Some(title))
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

fn choose_verdict(window: &mut Window, cx: &mut App, verdict: Verdict) {
    let label = match verdict {
        Verdict::Approved => return window.click("approve", cx),
        Verdict::ChangesRequested => "Request changes",
        Verdict::Dismissed => "Dismiss",
    };
    window.within("verdicts").click("popup", cx);
    let mut menu = window.within("popup-menu");
    let item = menu.find_by_label(label).path().last().cloned().unwrap();
    menu.click(item, cx);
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
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });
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

fn comment_on_both_sides(cx: &mut TestAppContext, window: AnyWindowHandle) {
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
}

fn decision_on_both_sides() -> serde_json::Value {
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
}

fn mode_button(mode: DiffMode) -> &'static str {
    match mode {
        DiffMode::Split => "split-diff",
        DiffMode::Unified => "unified-diff",
        mode => panic!("no button shows the diff in {mode:?} mode"),
    }
}

fn first_old_line(mode: DiffMode) -> Line {
    match mode {
        DiffMode::Split => line(Gutter::Old, 1),
        DiffMode::Unified => context_line(1, 1),
        mode => panic!("no row layout is known for {mode:?} mode"),
    }
}

fn show_as(cx: &mut TestAppContext, window: AnyWindowHandle, mode: DiffMode) {
    act(cx, window, |window, cx| window.click(mode_button(mode), cx));
    wait_until_shown_as(cx, window, mode);
}

fn wait_until_shown_as(cx: &mut TestAppContext, window: AnyWindowHandle, mode: DiffMode) {
    let first = first_old_line(mode);
    let (row_side, row) = first.row;
    let row = ElementId::from((row_side.row(), row));
    let gutter = ElementId::from(first.side.gutter());
    wait_until(
        cx,
        window,
        "the diff is shown in the chosen mode",
        |window, _| {
            window
                .find_all(("line", 0usize))
                .iter()
                .any(|number| number.path().contains(&row) && number.path().contains(&gutter))
        },
    );
}

fn comment_box_beneath(window: &Window, annotation: usize, last_line: Line) -> bool {
    let scope = ElementId::from(("annotation", annotation));
    let row = ElementId::from((last_line.side.row(), last_line.number - 1));
    window
        .find_all("annotation-comment")
        .iter()
        .any(|comment_box| comment_box.path().contains(&scope) && comment_box.path().contains(&row))
}

#[gpui_kit::test]
fn dragging_across_line_numbers_on_each_side_anchors_a_comment_to_that_side(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);

    comment_on_both_sides(cx, window);
    request_changes(cx, window);

    assert_eq!(decision_json(&daemon, &id), decision_on_both_sides());
}

#[gpui_kit::test]
fn comments_made_side_by_side_reach_the_decision_as_they_do_from_the_unified_diff(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    show_as(cx, window, DiffMode::Split);

    comment_on_both_sides(cx, window);
    request_changes(cx, window);

    assert_eq!(decision_json(&daemon, &id), decision_on_both_sides());
}

#[gpui_kit::test]
fn comments_stay_beneath_their_lines_as_the_diff_switches_mode(cx: &mut TestAppContext) {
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
    show_as(cx, window, DiffMode::Split);
    comment_on(
        cx,
        window,
        line(Gutter::New, 4),
        line(Gutter::New, 7),
        1,
        "return the error instead",
    );

    for layout in [DiffMode::Unified, DiffMode::Split, DiffMode::Unified] {
        show_as(cx, window, layout);
        act(cx, window, |window, _| {
            assert!(comment_box_beneath(window, 0, line(Gutter::Old, 5)));
            assert!(comment_box_beneath(window, 1, line(Gutter::New, 7)));
        });
    }
    request_changes(cx, window);

    assert_eq!(decision_json(&daemon, &id), decision_on_both_sides());
}

#[gpui_kit::test]
fn a_diff_opens_unified_until_another_mode_is_chosen_and_then_in_that_mode(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, first) = start_reviewing(&daemon, cx);
    wait_until_shown_as(cx, window, DiffMode::Unified);
    let second =
        Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
            .unwrap()
            .create(NewSession {
                filing: review_filing("Socket errors, again", "/repos/alpha"),
                snapshot: SOCKET_PATCH.to_owned(),
            })
            .unwrap();
    wait_until(cx, window, "the second session is listed", |window, _| {
        is_listed(window, "Socket errors, again")
    });

    show_as(cx, window, DiffMode::Split);
    for session in [&second, &first] {
        act(cx, window, |window, cx| {
            window.click(ElementId::Name(session.as_str().to_owned().into()), cx);
        });
        wait_until_shown_as(cx, window, DiffMode::Split);
    }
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
        is_listed(window, "Other")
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
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });
    wait_until(cx, window, "the session is decided", |window, _| {
        !is_listed(window, "Socket errors")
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
