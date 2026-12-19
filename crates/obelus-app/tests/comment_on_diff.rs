use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, ElementId, Modifiers, MouseButton, Pixels, Point,
    ScrollDelta, TestAppContext, Window, point, px,
};
use obelus_app::test_support::{
    AnnotationId, COMMENT_ON_LINE_SELECTION, START_COMMENT, choose_verdict, listed_titles,
    session_row_id, start_app, wait_until,
};
use obelus_client::{Client, ConnectOptions};
use obelus_diff::test_support::{
    below_line_id, diff_row_id, gutter_id, line_number_id, pinned_header_id, source_id,
};
use obelus_diff::{DiffMode, DiffSide};
use obelus_protocol::test_support::{annotate_session, review_filing};
use obelus_protocol::{NewSession, Ruling, SessionId, Verdict};
use obelusd::test_support::TestDaemon;
use serde_json::json;

const SOCKET_PATCH: &str = include_str!("fixtures/socket.patch");
const LONG_FILE_PATCH: &str = include_str!("fixtures/long-file.patch");
const LONG_FILE_LINES: usize = 80;
const TWO_HUNKS_PATCH: &str = include_str!("fixtures/two-hunks.patch");
const TWO_HUNKS_SHOWN_ROWS: usize = 10;
const TWO_HUNKS_SECOND_HUNK_STARTS_AT: usize = 20;
const TWO_HUNKS_FIRST_HUNK_NEW_LINES: usize = 4;
const MAX_TABS_TO_COMMENT_ON_SELECTION: usize = 8;

#[derive(Clone, Copy)]
struct Line {
    side: DiffSide,
    row: (DiffSide, usize),
    shown_at: usize,
}

const fn line(side: DiffSide, number: usize) -> Line {
    shown_line(side, number - 1)
}

const fn shown_line(side: DiffSide, shown_at: usize) -> Line {
    Line {
        side,
        row: (side, shown_at),
        shown_at,
    }
}

const fn unchanged_old_side(old: usize, new: usize) -> Line {
    Line {
        side: DiffSide::Original,
        row: (DiffSide::Modified, new - 1),
        shown_at: old - 1,
    }
}

const fn second_hunk_new_line(number: usize) -> Line {
    shown_line(
        DiffSide::Modified,
        number - TWO_HUNKS_SECOND_HUNK_STARTS_AT + TWO_HUNKS_FIRST_HUNK_NEW_LINES,
    )
}

fn start_reviewing(daemon: &TestDaemon, cx: &mut TestAppContext) -> (AnyWindowHandle, SessionId) {
    start_reviewing_patch(daemon, cx, SOCKET_PATCH, 13)
}

fn start_reviewing_patch(
    daemon: &TestDaemon,
    cx: &mut TestAppContext,
    patch: &str,
    shown_rows: usize,
) -> (AnyWindowHandle, SessionId) {
    let (window, id) = open_review(daemon, cx, patch);
    wait_until(cx, window, "the diff's lines are shown", |window, _| {
        window.find_all(source_id()).len() == shown_rows
    });
    (window, id)
}

fn open_review(
    daemon: &TestDaemon,
    cx: &mut TestAppContext,
    patch: &str,
) -> (AnyWindowHandle, SessionId) {
    let id = Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(NewSession {
            filing: review_filing("Socket errors", "/repos/alpha"),
            snapshot: patch.to_owned(),
            description: None,
            attachments: Vec::new(),
        })
        .unwrap();
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window)
            .iter()
            .any(|listed| listed == "Socket errors")
    });
    act(cx, window, |window, cx| {
        window.click(session_row_id(&id), cx);
    });
    (window, id)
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
    window
        .within(row_of(line))
        .within(gutter_id(line.side))
        .find(line_number_id(line.shown_at))
        .bounds()
        .center()
}

fn source(window: &mut Window, line: Line) -> Point<Pixels> {
    window
        .within(row_of(line))
        .find(source_id())
        .bounds()
        .center()
}

fn start_comment_button(window: &mut Window, line: Line) -> Point<Pixels> {
    window
        .within(row_of(line))
        .find(START_COMMENT)
        .bounds()
        .center()
}

fn scroll_diff(cx: &mut TestAppContext, window: AnyWindowHandle, by: f32) {
    act(cx, window, |window, cx| {
        window.scroll("diff-body", ScrollDelta::Pixels(point(px(0.), px(by))), cx);
    });
}

fn row_of(line: Line) -> ElementId {
    let (row_side, row) = line.row;
    diff_row_id(row_side, row)
}

fn is_shown(window: &Window, line: Line) -> bool {
    let row = row_of(line);
    window
        .find_all(source_id())
        .iter()
        .any(|source| source.path().contains(&row))
}

fn pinned_header_bottom(window: &Window) -> Option<Pixels> {
    let pinned = pinned_header_id(0);
    window
        .find_all("file-header")
        .into_iter()
        .find(|header| header.path().contains(&pinned))
        .map(|header| header.bounds().bottom())
}

fn whole_comment_in_view(window: &Window, annotation: usize) -> bool {
    let scope = ElementId::from(AnnotationId::Drafted(annotation));
    let within_scope = |id: &'static str, scope: &ElementId| {
        window
            .find_all(id)
            .into_iter()
            .find(|found| found.path().contains(scope))
            .map(|found| found.bounds())
    };
    let diff = window.find("diff-body").bounds();
    let uncovered_top = pinned_header_bottom(window).unwrap_or(diff.top());
    within_scope("unsaved-comment", &scope)
        .zip(within_scope("save-annotation", &scope))
        .is_some_and(|(card_top, card_bottom)| {
            uncovered_top <= card_top.top() && card_bottom.bottom() <= diff.bottom()
        })
}

fn hover(cx: &mut TestAppContext, window: AnyWindowHandle, line: Line) {
    act(cx, window, |window, cx| {
        let at = source(window, line);
        window.pointer_move(at, None, cx);
    });
    wait_until(cx, window, "the line offers a comment", |window, _| {
        window
            .within(row_of(line))
            .try_find(START_COMMENT)
            .is_some()
    });
}

fn select_first_three_lines_from_the_keyboard(cx: &mut TestAppContext, window: AnyWindowHandle) {
    act(cx, window, |window, cx| {
        window
            .within(diff_row_id(DiffSide::Modified, 0))
            .click(source_id(), cx);
        for _ in 0..3 {
            window.press("shift-down", cx);
        }
    });
    wait_until(cx, window, "the selection offers a comment", |window, _| {
        window
            .within(diff_row_id(DiffSide::Modified, 2))
            .try_find(COMMENT_ON_LINE_SELECTION)
            .is_some()
    });
}

fn tab_to_comment_on_line_selection(cx: &mut TestAppContext, window: AnyWindowHandle) {
    act(cx, window, |window, cx| {
        for _ in 0..MAX_TABS_TO_COMMENT_ON_SELECTION {
            if window.find(COMMENT_ON_LINE_SELECTION).focused() == Some(true) {
                return;
            }
            window.press("tab", cx);
        }
        assert_eq!(window.find(COMMENT_ON_LINE_SELECTION).focused(), Some(true));
    });
}

fn assert_first_three_lines_commented(daemon: &TestDaemon, id: &SessionId) {
    assert_eq!(
        decision_json(daemon, id)["annotations"],
        json!([{
            "new": {"file": "src/socket.rs", "lines": [1, 3]},
            "quote": "use std::os::unix::net::UnixListener;\nuse std::path::Path;\n",
            "comment": "from the keyboard",
        }])
    );
}

fn pick_from_start_comment(cx: &mut TestAppContext, window: AnyWindowHandle, from: Line, to: Line) {
    hover(cx, window, from);
    act(cx, window, |window, cx| {
        let pressed = start_comment_button(window, from);
        window.pointer_down(pressed, MouseButton::Left, cx);
        let released = if from.row == to.row {
            pressed
        } else {
            source(window, to)
        };
        window.pointer_move(released, Some(MouseButton::Left), cx);
        window.pointer_up(released, MouseButton::Left, cx);
    });
    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, 0)
    });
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
    let scope = ElementId::from(AnnotationId::Drafted(annotation));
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
            .within(AnnotationId::Drafted(annotation))
            .click("annotation-comment", cx);
        window.input(comment, cx);
    });
}

fn click_in_comment(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    annotation: usize,
    button: &'static str,
) {
    act(cx, window, |window, cx| {
        window
            .within(AnnotationId::Drafted(annotation))
            .click(button, cx);
    });
    cx.run_until_parked();
}

fn write_comment(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    annotation: usize,
    comment: &str,
) {
    type_comment(cx, window, annotation, comment);
    click_in_comment(cx, window, annotation, "save-annotation");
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
    write_comment(cx, window, annotation, comment);
}

fn saved_comment(window: &Window, annotation: usize) -> Option<String> {
    let scope = ElementId::from(AnnotationId::Drafted(annotation));
    window
        .find_all("saved-comment")
        .into_iter()
        .find(|saved| saved.path().contains(&scope))
        .and_then(|saved| saved.label().map(str::to_owned))
}

fn request_changes(cx: &mut TestAppContext, window: AnyWindowHandle) {
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });
    wait_until(cx, window, "the session is decided", |window, _| {
        window.try_find("nothing-to-review").is_some()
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
        line(DiffSide::Original, 4),
        line(DiffSide::Original, 5),
        0,
        "keep the panic message",
    );
    comment_on(
        cx,
        window,
        line(DiffSide::Modified, 4),
        line(DiffSide::Modified, 7),
        1,
        "return the error instead",
    );
}

fn decision_on_both_sides() -> serde_json::Value {
    json!({
        "decision": "changes_requested",
        "annotations": [
            {
                "old": {"file": "src/socket.rs", "lines": [4, 5]},
                "quote": "pub fn bind(path: &Path) -> UnixListener {\n    UnixListener::bind(path).unwrap()",
                "comment": "keep the panic message",
            },
            {
                "new": {"file": "src/socket.rs", "lines": [4, 7]},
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

fn is_shown_as(window: &Window, mode: DiffMode) -> bool {
    let numbered = |line: Line| {
        let row = row_of(line);
        let gutter = gutter_id(line.side);
        window
            .find_all(line_number_id(line.shown_at))
            .iter()
            .any(|number| number.path().contains(&row) && number.path().contains(&gutter))
    };
    let (old, new) = (line(DiffSide::Original, 1), line(DiffSide::Modified, 1));
    match mode {
        DiffMode::Split => numbered(old) && numbered(new),
        DiffMode::Unified => numbered(new) && !numbered(unchanged_old_side(1, 1)),
        mode => panic!("no row layout is known for {mode:?} mode"),
    }
}

fn show_as(cx: &mut TestAppContext, window: AnyWindowHandle, mode: DiffMode) {
    act(cx, window, |window, cx| window.click(mode_button(mode), cx));
    wait_until_shown_as(cx, window, mode);
}

fn wait_until_shown_as(cx: &mut TestAppContext, window: AnyWindowHandle, mode: DiffMode) {
    wait_until(
        cx,
        window,
        "the diff is shown in the chosen mode",
        |window, _| is_shown_as(window, mode),
    );
}

fn comment_beneath(window: &Window, annotation: usize, last_line: Line) -> bool {
    let scope = ElementId::from(AnnotationId::Drafted(annotation));
    let below = below_line_id(last_line.side, last_line.shown_at);
    let line = window
        .find_all(source_id())
        .into_iter()
        .find(|source| source.path().contains(&row_of(last_line)));
    window.find_all("saved-comment").iter().any(|comment_box| {
        comment_box.path().contains(&scope)
            && comment_box.path().contains(&below)
            && line
                .as_ref()
                .is_some_and(|line| line.bounds().bottom() <= comment_box.bounds().top())
    })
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
        line(DiffSide::Original, 4),
        line(DiffSide::Original, 5),
        0,
        "keep the panic message",
    );
    show_as(cx, window, DiffMode::Split);
    comment_on(
        cx,
        window,
        line(DiffSide::Modified, 4),
        line(DiffSide::Modified, 7),
        1,
        "return the error instead",
    );

    for layout in [DiffMode::Unified, DiffMode::Split, DiffMode::Unified] {
        show_as(cx, window, layout);
        act(cx, window, |window, _| {
            assert!(comment_beneath(window, 0, line(DiffSide::Original, 5)));
            assert!(comment_beneath(window, 1, line(DiffSide::Modified, 7)));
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
                description: None,
                attachments: Vec::new(),
            })
            .unwrap();
    wait_until(cx, window, "the second session is listed", |window, _| {
        listed_titles(window)
            .iter()
            .any(|listed| listed == "Socket errors, again")
    });

    show_as(cx, window, DiffMode::Split);
    for session in [&second, &first] {
        act(cx, window, |window, cx| {
            window.click(session_row_id(session), cx);
        });
        wait_until_shown_as(cx, window, DiffMode::Split);
    }
}

#[gpui_kit::test]
fn dragging_upwards_over_unchanged_lines_anchors_the_old_side_in_order(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    show_as(cx, window, DiffMode::Split);

    comment_on(
        cx,
        window,
        line(DiffSide::Original, 2),
        line(DiffSide::Original, 1),
        0,
        "sort these",
    );
    show_as(cx, window, DiffMode::Unified);
    act(cx, window, |window, _| {
        assert!(comment_beneath(window, 0, unchanged_old_side(2, 2)));
    });
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "old": {"file": "src/socket.rs", "lines": [1, 2]},
            "quote": "use std::os::unix::net::UnixListener;\nuse std::path::Path;",
            "comment": "sort these",
        }])
    );
}

#[gpui_kit::test]
fn a_unified_drag_from_removed_over_added_lines_anchors_both_sides(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);

    comment_on(
        cx,
        window,
        line(DiffSide::Original, 5),
        line(DiffSide::Modified, 5),
        0,
        "both sides",
    );
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "old": {"file": "src/socket.rs", "lines": [5, 5]},
            "new": {"file": "src/socket.rs", "lines": [4, 5]},
            "quote": "    UnixListener::bind(path).unwrap()\npub fn bind(path: &Path) -> std::io::Result<UnixListener> {\n    UnixListener::bind(path).inspect_err(|error| {",
            "comment": "both sides",
        }])
    );
}

#[gpui_kit::test]
fn a_unified_drag_from_the_start_comment_button_across_sides_anchors_both_sides(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);

    pick_from_start_comment(
        cx,
        window,
        line(DiffSide::Original, 4),
        line(DiffSide::Modified, 7),
    );
    write_comment(cx, window, 0, "both sides");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0],
        json!({
            "old": {"file": "src/socket.rs", "lines": [4, 5]},
            "new": {"file": "src/socket.rs", "lines": [4, 7]},
            "quote": "pub fn bind(path: &Path) -> UnixListener {\n    UnixListener::bind(path).unwrap()\npub fn bind(path: &Path) -> std::io::Result<UnixListener> {\n    UnixListener::bind(path).inspect_err(|error| {\n        tracing::error!(%error, \"failed to bind the socket\");\n    })",
            "comment": "both sides",
        })
    );
}

#[gpui_kit::test]
fn a_split_drag_from_the_start_comment_button_across_sides_starts_again_on_the_other_side(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    show_as(cx, window, DiffMode::Split);
    let (from, to) = (line(DiffSide::Original, 5), line(DiffSide::Modified, 5));
    hover(cx, window, from);

    act(cx, window, |window, cx| {
        let pressed = start_comment_button(window, from);
        window.pointer_down(pressed, MouseButton::Left, cx);
        let released = line_number(window, to);
        window.pointer_move(released, Some(MouseButton::Left), cx);
        window.pointer_up(released, MouseButton::Left, cx);
    });
    write_comment(cx, window, 0, "only the new line");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "new": {"file": "src/socket.rs", "lines": [5, 5]},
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
        line(DiffSide::Modified, 7),
        line(DiffSide::Modified, 7),
        0,
        "drop the braces",
    );
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "new": {"file": "src/socket.rs", "lines": [7, 7]},
            "quote": "    })",
            "comment": "drop the braces",
        }])
    );
}

#[gpui_kit::test]
fn a_blank_comment_box_moves_to_the_next_line_selection(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    select(
        cx,
        window,
        line(DiffSide::Modified, 4),
        line(DiffSide::Modified, 4),
        0,
    );

    comment_on(
        cx,
        window,
        line(DiffSide::Original, 4),
        line(DiffSide::Original, 4),
        0,
        "the old signature",
    );
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "old": {"file": "src/socket.rs", "lines": [4, 4]},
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
        line(DiffSide::Modified, 4),
        line(DiffSide::Modified, 4),
        0,
        "never mind",
    );
    comment_on(
        cx,
        window,
        line(DiffSide::Modified, 6),
        line(DiffSide::Modified, 6),
        1,
        "  ",
    );

    act(cx, window, |window, cx| {
        window
            .within(AnnotationId::Drafted(0))
            .click("remove-annotation", cx);
    });
    wait_until(cx, window, "the removed comment is gone", |window, _| {
        saved_comment(window, 0).is_none()
    });
    request_changes(cx, window);

    assert_eq!(decision_json(&daemon, &id)["annotations"], json!([]));
}

#[gpui_kit::test]
fn selecting_lines_from_the_keyboard_opens_no_comment_box(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);

    act(cx, window, |window, cx| {
        window
            .within(diff_row_id(DiffSide::Modified, 0))
            .click(source_id(), cx);
        window.press("secondary-a", cx);
        window.press("shift-down", cx);
    });
    cx.run_until_parked();

    act(cx, window, |window, _| {
        assert!(window.find_all("annotation-comment").is_empty());
    });
}

#[gpui_kit::test]
fn lines_selected_from_the_keyboard_offer_a_comment_on_all_of_them(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);

    select_first_three_lines_from_the_keyboard(cx, window);

    act(cx, window, |window, _| {
        assert_eq!(
            window.find(COMMENT_ON_LINE_SELECTION).label(),
            Some("Comment on new lines 1 to 3")
        );
    });
}

#[gpui_kit::test]
fn tab_then_enter_comments_on_lines_selected_from_the_keyboard(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    select_first_three_lines_from_the_keyboard(cx, window);
    tab_to_comment_on_line_selection(cx, window);

    act(cx, window, |window, cx| window.press("enter", cx));

    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, 0)
    });
    act(cx, window, |window, cx| {
        window.input("from the keyboard", cx)
    });
    click_in_comment(cx, window, 0, "save-annotation");
    request_changes(cx, window);
    assert_first_three_lines_commented(&daemon, &id);
}

#[gpui_kit::test]
fn space_comments_on_lines_selected_from_the_keyboard(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    select_first_three_lines_from_the_keyboard(cx, window);
    tab_to_comment_on_line_selection(cx, window);

    act(cx, window, |window, cx| window.press("space", cx));

    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, 0)
    });
}

#[gpui_kit::test]
fn clicking_the_line_selection_button_comments_on_the_whole_line_selection(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    select_first_three_lines_from_the_keyboard(cx, window);

    act(cx, window, |window, cx| {
        window
            .within(diff_row_id(DiffSide::Modified, 2))
            .click(COMMENT_ON_LINE_SELECTION, cx);
    });

    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, 0)
    });
    write_comment(cx, window, 0, "from the keyboard");
    request_changes(cx, window);
    assert_first_three_lines_commented(&daemon, &id);
}

#[gpui_kit::test]
fn hovering_another_line_keeps_the_focused_line_selection_button(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    select_first_three_lines_from_the_keyboard(cx, window);
    tab_to_comment_on_line_selection(cx, window);

    hover(cx, window, line(DiffSide::Modified, 7));

    act(cx, window, |window, _| {
        assert_eq!(window.find(COMMENT_ON_LINE_SELECTION).focused(), Some(true));
    });
}

#[gpui_kit::test]
fn the_start_comment_button_leaves_when_the_pointer_moves_onto_the_file_header(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    hover(cx, window, line(DiffSide::Modified, 5));

    act(cx, window, |window, cx| {
        let header = window
            .find_by_label("Collapse src/socket.rs")
            .bounds()
            .center();
        window.pointer_move(header, None, cx);
    });

    wait_until(cx, window, "no line offers a comment", |window, _| {
        window.find_all(START_COMMENT).is_empty()
    });
}

#[gpui_kit::test]
fn the_start_comment_button_stays_while_the_pointer_moves_down_the_lines(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    hover(cx, window, line(DiffSide::Modified, 5));

    hover(cx, window, line(DiffSide::Modified, 6));
    cx.run_until_parked();

    act(cx, window, |window, cx| {
        window.render_frame(cx);
        assert_eq!(
            window
                .within(diff_row_id(DiffSide::Modified, 5))
                .find(START_COMMENT)
                .label(),
            Some("Comment on new line 6")
        );
    });
}

#[gpui_kit::test]
fn the_start_comment_button_leaves_with_the_pointer(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    hover(cx, window, line(DiffSide::Modified, 5));

    act(cx, window, |window, cx| {
        window.pointer_move(point(px(1.), px(1.)), None, cx);
    });

    wait_until(cx, window, "no line offers a comment", |window, _| {
        window.find_all(START_COMMENT).is_empty()
    });
}

const CLEAR_OF_THE_HEADER_EDGE: Pixels = px(4.);
const SCROLL_STEP_SHORTER_THAN_A_ROW: f32 = 4.;
const MAX_SCROLL_STEPS_TO_SPLIT_A_LINE: usize = 20;

struct SplitByThePinnedHeader {
    line: Line,
    line_number: Bounds<Pixels>,
    covered_to: Pixels,
}

fn line_split_by_the_pinned_header(window: &Window) -> Option<SplitByThePinnedHeader> {
    let covered_to = pinned_header_bottom(window)?;
    (0..LONG_FILE_LINES)
        .map(|shown_at| shown_line(DiffSide::Modified, shown_at))
        .find_map(|line| {
            let line_number = window
                .find_all(line_number_id(line.shown_at))
                .into_iter()
                .find(|number| number.path().contains(&row_of(line)))?
                .bounds();
            let split = line_number.top() + CLEAR_OF_THE_HEADER_EDGE < covered_to
                && covered_to + CLEAR_OF_THE_HEADER_EDGE < line_number.bottom();
            split.then_some(SplitByThePinnedHeader {
                line,
                line_number,
                covered_to,
            })
        })
}

fn scroll_until_a_line_is_split_by_the_pinned_header(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
) -> SplitByThePinnedHeader {
    scroll_diff(cx, window, -200.);
    for _ in 0..MAX_SCROLL_STEPS_TO_SPLIT_A_LINE {
        let split = cx
            .update_window(window, |_, window, cx| {
                window.render_frame(cx);
                line_split_by_the_pinned_header(window)
            })
            .unwrap();
        if let Some(split) = split {
            return split;
        }
        scroll_diff(cx, window, -SCROLL_STEP_SHORTER_THAN_A_ROW);
    }
    panic!("no line came to sit partly under the pinned file header");
}

#[gpui_kit::test]
fn a_line_partly_under_the_pinned_file_header_offers_a_comment_only_where_it_shows(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = open_review(&daemon, cx, LONG_FILE_PATCH);
    wait_until(cx, window, "the diff is shown", |window, _| {
        is_shown(window, line(DiffSide::Modified, 1))
    });
    let split = scroll_until_a_line_is_split_by_the_pinned_header(cx, window);
    let across = cx
        .update_window(window, |_, window, _| source(window, split.line).x)
        .unwrap();
    let shown = point(across, (split.covered_to + split.line_number.bottom()) / 2.);
    let covered = point(across, (split.line_number.top() + split.covered_to) / 2.);

    act(cx, window, |window, cx| {
        window.pointer_move(shown, None, cx)
    });
    wait_until(
        cx,
        window,
        "the shown part offers a comment",
        |window, _| {
            window
                .within(row_of(split.line))
                .try_find(START_COMMENT)
                .is_some_and(|offer| {
                    offer.label().map(str::to_owned)
                        == Some(format!("Comment on new line {}", split.line.shown_at + 1))
                })
        },
    );

    act(cx, window, |window, cx| {
        window.pointer_move(covered, None, cx)
    });
    wait_until(
        cx,
        window,
        "the covered part offers no comment",
        |window, _| window.find_all(START_COMMENT).is_empty(),
    );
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
        listed_titles(window).iter().any(|listed| listed == "Other")
    });
    comment_on(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
        "kept",
    );

    act(cx, window, |window, cx| {
        window.click(session_row_id(&other), cx);
    });
    wait_until(cx, window, "the other session is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    });
    act(cx, window, |window, cx| {
        window.click(session_row_id(&id), cx);
    });
    wait_until(cx, window, "the comment is shown again", |window, _| {
        saved_comment(window, 0).as_deref() == Some("kept")
    });
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });
    wait_until(cx, window, "the session is decided", |window, _| {
        !listed_titles(window)
            .iter()
            .any(|listed| listed == "Socket errors")
    });

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "new": {"file": "src/socket.rs", "lines": [5, 5]},
            "quote": "    UnixListener::bind(path).inspect_err(|error| {",
            "comment": "kept",
        }])
    );
}

#[gpui_kit::test]
fn hovering_a_line_offers_to_start_a_comment_on_that_line_alone(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);

    hover(cx, window, line(DiffSide::Modified, 5));

    act(cx, window, |window, _| {
        let offers = window.find_all(START_COMMENT);
        assert_eq!(offers.len(), 1);
        assert_eq!(
            window
                .within(diff_row_id(DiffSide::Modified, 4))
                .find(START_COMMENT)
                .label(),
            Some("Comment on new line 5")
        );
    });
}

#[gpui_kit::test]
fn the_code_stays_put_when_the_first_line_is_hovered(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    let code_before = cx
        .update_window(window, |_, window, _| {
            source(window, line(DiffSide::Modified, 5))
        })
        .unwrap();

    hover(cx, window, line(DiffSide::Modified, 5));

    let code_after = cx
        .update_window(window, |_, window, _| {
            source(window, line(DiffSide::Modified, 5))
        })
        .unwrap();
    assert_eq!(code_before, code_after);
}

#[gpui_kit::test]
fn dragging_from_the_start_comment_button_anchors_a_comment_to_the_lines_passed_over(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);

    pick_from_start_comment(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 7),
    );
    write_comment(cx, window, 0, "return the error");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "new": {"file": "src/socket.rs", "lines": [5, 7]},
            "quote": "    UnixListener::bind(path).inspect_err(|error| {\n        tracing::error!(%error, \"failed to bind the socket\");\n    })",
            "comment": "return the error",
        }])
    );
}

#[gpui_kit::test]
fn dragging_upwards_from_the_start_comment_button_anchors_the_lines_in_order(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);

    pick_from_start_comment(
        cx,
        window,
        line(DiffSide::Original, 5),
        line(DiffSide::Original, 4),
    );
    write_comment(cx, window, 0, "the old body");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "old": {"file": "src/socket.rs", "lines": [4, 5]},
            "quote": "pub fn bind(path: &Path) -> UnixListener {\n    UnixListener::bind(path).unwrap()",
            "comment": "the old body",
        }])
    );
}

#[gpui_kit::test]
fn pressing_the_start_comment_button_without_dragging_anchors_that_line(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);

    pick_from_start_comment(
        cx,
        window,
        line(DiffSide::Modified, 7),
        line(DiffSide::Modified, 7),
    );
    write_comment(cx, window, 0, "drop the braces");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "new": {"file": "src/socket.rs", "lines": [7, 7]},
            "quote": "    })",
            "comment": "drop the braces",
        }])
    );
}

#[gpui_kit::test]
fn a_press_released_outside_the_window_leaves_nothing_to_annotate_on_the_next_click(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    hover(cx, window, line(DiffSide::Modified, 5));

    act(cx, window, |window, cx| {
        let pressed = start_comment_button(window, line(DiffSide::Modified, 5));
        window.pointer_down(pressed, MouseButton::Left, cx);
        let released_elsewhere = source(window, line(DiffSide::Modified, 7));
        window.pointer_move(released_elsewhere, None, cx);
        let clicked = source(window, line(DiffSide::Modified, 8));
        window.pointer_move(clicked, None, cx);
        window.pointer_down(clicked, MouseButton::Left, cx);
        window.pointer_up(clicked, MouseButton::Left, cx);
    });
    cx.run_until_parked();

    act(cx, window, |window, cx| {
        window.render_frame(cx);
        assert!(!has_comment_box(window, 0));
    });
}

#[gpui_kit::test]
fn shift_pressing_the_start_comment_button_extends_the_selection_to_that_line(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    pick_from_start_comment(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
    );
    hover(cx, window, line(DiffSide::Modified, 7));

    act(cx, window, |window, cx| {
        let pressed = start_comment_button(window, line(DiffSide::Modified, 7));
        window.change_modifiers(
            Modifiers {
                shift: true,
                ..Modifiers::default()
            },
            cx,
        );
        window.pointer_down(pressed, MouseButton::Left, cx);
        window.pointer_up(pressed, MouseButton::Left, cx);
        window.change_modifiers(Modifiers::default(), cx);
    });
    write_comment(cx, window, 0, "return the error");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["new"]["lines"],
        json!([5, 7])
    );
}

#[gpui_kit::test]
fn a_new_comment_is_unsaved_until_saved_and_then_reads_as_finished(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    select(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
    );
    type_comment(cx, window, 0, "return the error");

    act(cx, window, |window, _| {
        let comment = window.within(AnnotationId::Drafted(0));
        assert_eq!(comment.find("unsaved-comment").label(), Some("Unsaved"));
        assert!(comment.try_find("saved-comment").is_none());
    });
    click_in_comment(cx, window, 0, "save-annotation");

    act(cx, window, |window, _| {
        assert_eq!(
            saved_comment(window, 0).as_deref(),
            Some("return the error")
        );
        let comment = window.within(AnnotationId::Drafted(0));
        assert!(comment.try_find("annotation-comment").is_none());
        assert!(comment.try_find("unsaved-comment").is_none());
        assert_eq!(comment.find("edit-annotation").label(), Some("Edit"));
        assert_eq!(comment.find("remove-annotation").label(), Some("Remove"));
    });
}

#[gpui_kit::test]
fn a_reopened_comment_is_sent_as_edited_once_saved_again(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    comment_on(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
        "return the error",
    );

    click_in_comment(cx, window, 0, "edit-annotation");
    act(cx, window, |window, cx| {
        window
            .within(AnnotationId::Drafted(0))
            .input(", please", cx);
    });
    click_in_comment(cx, window, 0, "save-annotation");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["comment"],
        json!("return the error, please")
    );
}

#[gpui_kit::test]
fn cancelling_an_edit_restores_the_saved_comment(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    comment_on(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
        "return the error",
    );

    click_in_comment(cx, window, 0, "edit-annotation");
    act(cx, window, |window, cx| {
        window
            .within(AnnotationId::Drafted(0))
            .input(" never mind", cx);
    });
    click_in_comment(cx, window, 0, "cancel-annotation");
    wait_until(
        cx,
        window,
        "the saved comment is shown again",
        |window, _| saved_comment(window, 0).as_deref() == Some("return the error"),
    );
    click_in_comment(cx, window, 0, "edit-annotation");
    click_in_comment(cx, window, 0, "save-annotation");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["comment"],
        json!("return the error")
    );
}

#[gpui_kit::test]
fn cancelling_a_new_comment_discards_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    select(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
    );
    type_comment(cx, window, 0, "never mind");

    click_in_comment(cx, window, 0, "cancel-annotation");
    wait_until(cx, window, "the comment is gone", |window, _| {
        !has_comment_box(window, 0)
    });
    request_changes(cx, window);

    assert_eq!(decision_json(&daemon, &id)["annotations"], json!([]));
}

#[gpui_kit::test]
fn cmd_enter_in_a_comment_saves_it(cx: &mut TestAppContext) {
    assert_enter_chord_saves_the_comment("cmd-enter", cx);
}

#[gpui_kit::test]
fn ctrl_enter_in_a_comment_saves_it(cx: &mut TestAppContext) {
    assert_enter_chord_saves_the_comment("ctrl-enter", cx);
}

fn assert_enter_chord_saves_the_comment(chord: &str, cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    select(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
    );
    type_comment(cx, window, 0, "return the error");

    act(cx, window, |window, cx| window.press(chord, cx));
    wait_until(cx, window, "the comment is saved", |window, _| {
        saved_comment(window, 0).as_deref() == Some("return the error")
    });
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["comment"],
        json!("return the error")
    );
}

#[gpui_kit::test]
fn cmd_enter_in_a_blank_comment_keeps_it_open(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    select(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
    );
    type_comment(cx, window, 0, "");

    act(cx, window, |window, cx| window.press("cmd-enter", cx));
    cx.run_until_parked();

    act(cx, window, |window, _| assert!(has_comment_box(window, 0)));
    assert_eq!(save_disabled(cx, window, 0), Some(true));
}

#[gpui_kit::test]
fn escape_in_a_new_blank_comment_discards_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    select(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
    );
    type_comment(cx, window, 0, "  ");

    act(cx, window, |window, cx| window.press("escape", cx));
    wait_until(cx, window, "the comment is gone", |window, _| {
        !has_comment_box(window, 0)
    });
    request_changes(cx, window);

    assert_eq!(decision_json(&daemon, &id)["annotations"], json!([]));
}

#[gpui_kit::test]
fn escape_in_a_comment_with_text_leaves_it_unsaved_and_takes_no_more_typing(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    select(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
    );
    type_comment(cx, window, 0, "return the error");

    act(cx, window, |window, cx| {
        window.press("escape", cx);
        window.input(" now", cx);
    });
    assert_ne!(save_disabled(cx, window, 0), Some(true));

    act(cx, window, |window, _| {
        assert!(has_comment_box(window, 0));
        assert_eq!(
            window
                .within(AnnotationId::Drafted(0))
                .find("unsaved-comment")
                .label(),
            Some("Unsaved")
        );
    });
    click_in_comment(cx, window, 0, "save-annotation");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["comment"],
        json!("return the error")
    );
}

#[gpui_kit::test]
fn escape_in_a_reopened_comment_cleared_of_text_leaves_it_unsaved_and_takes_no_more_typing(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    comment_on(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
        "return the error",
    );
    click_in_comment(cx, window, 0, "edit-annotation");
    act(cx, window, |window, cx| {
        let mut comment = window.within(AnnotationId::Drafted(0));
        comment.press("secondary-a", cx);
        comment.press("backspace", cx);
    });
    assert_eq!(save_disabled(cx, window, 0), Some(true));

    act(cx, window, |window, cx| {
        window.press("escape", cx);
        window.input("more", cx);
    });
    assert_eq!(save_disabled(cx, window, 0), Some(true));

    act(cx, window, |window, _| {
        assert!(has_comment_box(window, 0));
        assert_eq!(
            window
                .within(AnnotationId::Drafted(0))
                .find("unsaved-comment")
                .label(),
            Some("Unsaved")
        );
    });
}

#[gpui_kit::test]
fn choosing_a_verdict_with_an_unsaved_comment_takes_the_reviewer_to_it_instead(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    comment_on(
        cx,
        window,
        line(DiffSide::Modified, 4),
        line(DiffSide::Modified, 4),
        0,
        "saved",
    );
    select(
        cx,
        window,
        line(DiffSide::Modified, 7),
        line(DiffSide::Modified, 7),
        1,
    );
    type_comment(cx, window, 1, "drop the braces");
    act(cx, window, |window, cx| {
        window
            .within(diff_row_id(DiffSide::Modified, 0))
            .click(source_id(), cx)
    });

    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });
    cx.run_until_parked();

    act(cx, window, |window, cx| {
        assert!(
            listed_titles(window)
                .iter()
                .any(|listed| listed == "Socket errors")
        );
        window
            .within(AnnotationId::Drafted(1))
            .input(", please", cx);
    });
    click_in_comment(cx, window, 1, "save-annotation");
    request_changes(cx, window);
    assert_eq!(
        decision_json(&daemon, &id)["annotations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|annotation| annotation["comment"].clone())
            .collect::<Vec<_>>(),
        [json!("saved"), json!("drop the braces, please")]
    );
}

#[gpui_kit::test]
fn choosing_a_verdict_with_an_unsaved_comment_scrolled_away_scrolls_back_to_it(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = open_review(&daemon, cx, LONG_FILE_PATCH);
    wait_until(cx, window, "the diff is shown", |window, _| {
        is_shown(window, line(DiffSide::Modified, 1))
    });
    let commented = line(DiffSide::Modified, 40);
    while !cx
        .update_window(window, |_, window, cx| {
            window.render_frame(cx);
            is_shown(window, commented)
        })
        .unwrap()
    {
        scroll_diff(cx, window, -200.);
    }
    select(cx, window, commented, commented, 0);
    type_comment(cx, window, 0, "rename");
    scroll_diff(cx, window, 10_000.);
    wait_until(cx, window, "the comment is scrolled away", |window, _| {
        !whole_comment_in_view(window, 0)
    });

    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });

    wait_until(
        cx,
        window,
        "the comment is scrolled back into view",
        |window, _| whole_comment_in_view(window, 0),
    );
    act(cx, window, |window, cx| window.input(" the line", cx));
    click_in_comment(cx, window, 0, "save-annotation");
    request_changes(cx, window);
    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["comment"],
        json!("rename the line")
    );
}

#[gpui_kit::test]
fn choosing_a_verdict_while_a_reopened_comment_is_cleared_still_takes_the_reviewer_to_it(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    comment_on(
        cx,
        window,
        line(DiffSide::Modified, 4),
        line(DiffSide::Modified, 4),
        0,
        "saved",
    );
    click_in_comment(cx, window, 0, "edit-annotation");
    act(cx, window, |window, cx| {
        let mut comment = window.within(AnnotationId::Drafted(0));
        comment.press("secondary-a", cx);
        comment.press("backspace", cx);
    });

    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::Approved)
    });
    cx.run_until_parked();

    act(cx, window, |window, _| {
        assert!(
            listed_titles(window)
                .iter()
                .any(|listed| listed == "Socket errors")
        );
        assert_eq!(
            window
                .within(AnnotationId::Drafted(0))
                .find("unsaved-comment")
                .label(),
            Some("Unsaved")
        );
    });
}

#[gpui_kit::test]
fn typing_after_saving_a_comment_leaves_it_as_saved(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing(&daemon, cx);
    comment_on(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
        "return the error",
    );

    act(cx, window, |window, cx| window.input(" and more", cx));
    cx.run_until_parked();
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"][0]["comment"],
        json!("return the error")
    );
}

fn drag_over_line_numbers_one_move_per_update(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    [pressed, passed, released]: [Line; 3],
) {
    act(cx, window, |window, cx| {
        let at = line_number(window, pressed);
        window.pointer_down(at, MouseButton::Left, cx);
    });
    act(cx, window, |window, cx| {
        let at = line_number(window, passed);
        window.pointer_move(at, Some(MouseButton::Left), cx);
    });
    act(cx, window, |window, cx| {
        let at = line_number(window, released);
        window.pointer_move(at, Some(MouseButton::Left), cx);
        window.pointer_up(at, MouseButton::Left, cx);
    });
    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, 0)
    });
}

fn decision_on_the_second_hunk() -> serde_json::Value {
    json!([{
        "new": {"file": "src/socket.rs", "lines": [20, 22]},
        "quote": "pub fn remove(path: &Path) {\n    std::fs::remove_file(path).ok();\n}",
        "comment": "only the second hunk",
    }])
}

#[gpui_kit::test]
fn a_drag_over_line_numbers_into_another_hunk_starts_again_in_that_hunk(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing_patch(&daemon, cx, TWO_HUNKS_PATCH, TWO_HUNKS_SHOWN_ROWS);

    drag_over_line_numbers_one_move_per_update(
        cx,
        window,
        [
            line(DiffSide::Modified, 3),
            second_hunk_new_line(20),
            second_hunk_new_line(22),
        ],
    );
    write_comment(cx, window, 0, "only the second hunk");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        decision_on_the_second_hunk()
    );
}

#[gpui_kit::test]
fn a_drag_from_the_start_comment_button_into_another_hunk_starts_again_in_that_hunk(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_reviewing_patch(&daemon, cx, TWO_HUNKS_PATCH, TWO_HUNKS_SHOWN_ROWS);
    let pressed = line(DiffSide::Modified, 3);
    hover(cx, window, pressed);

    act(cx, window, |window, cx| {
        let [passed, released] =
            [second_hunk_new_line(20), second_hunk_new_line(22)].map(|line| source(window, line));
        let pressed = start_comment_button(window, pressed);
        window.pointer_down(pressed, MouseButton::Left, cx);
        window.pointer_move(passed, Some(MouseButton::Left), cx);
        window.pointer_move(released, Some(MouseButton::Left), cx);
        window.pointer_up(released, MouseButton::Left, cx);
    });
    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, 0)
    });
    write_comment(cx, window, 0, "only the second hunk");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        decision_on_the_second_hunk()
    );
}

#[gpui_kit::test]
fn selecting_every_line_of_a_two_hunk_diff_keeps_both_hunks_selected(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing_patch(&daemon, cx, TWO_HUNKS_PATCH, TWO_HUNKS_SHOWN_ROWS);

    act(cx, window, |window, cx| {
        window
            .within(diff_row_id(DiffSide::Modified, 0))
            .click(source_id(), cx);
        window.press("secondary-a", cx);
    });
    cx.run_until_parked();
    act(cx, window, |window, cx| window.press("secondary-c", cx));
    cx.run_until_parked();

    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(
        copied.as_deref(),
        Some(
            "use std::os::unix::net::UnixListener;\nuse std::path::{Path, PathBuf};\nuse std::time::Duration;\npub fn bind(path: &Path) -> UnixListener {\npub fn remove(path: &Path) {\n    std::fs::remove_file(path).ok();\n}\npub fn exists(path: &Path) -> bool {\n"
        )
    );
    act(cx, window, |window, _| {
        assert!(window.find_all("annotation-comment").is_empty());
    });
}

fn save_disabled(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    annotation: usize,
) -> Option<bool> {
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window
            .within(AnnotationId::Drafted(annotation))
            .find("save-annotation")
            .disabled()
    })
    .unwrap()
}

#[gpui_kit::test]
fn save_is_disabled_while_a_new_comment_is_blank(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    select(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
    );
    type_comment(cx, window, 0, "  \n ");

    assert_eq!(save_disabled(cx, window, 0), Some(true));

    type_comment(cx, window, 0, "return the error");
    click_in_comment(cx, window, 0, "save-annotation");

    wait_until(cx, window, "the comment is saved", |window, _| {
        saved_comment(window, 0).is_some()
    });
}

#[gpui_kit::test]
fn save_is_disabled_once_a_reopened_comment_is_cleared(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_reviewing(&daemon, cx);
    comment_on(
        cx,
        window,
        line(DiffSide::Modified, 5),
        line(DiffSide::Modified, 5),
        0,
        "return the error",
    );
    click_in_comment(cx, window, 0, "edit-annotation");
    act(cx, window, |window, cx| {
        let mut comment = window.within(AnnotationId::Drafted(0));
        comment.press("secondary-a", cx);
        comment.press("backspace", cx);
    });

    assert_eq!(save_disabled(cx, window, 0), Some(true));
}
