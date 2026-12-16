use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::base::Scrollbar;
use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, ElementId, MouseButton, Role, ScrollDelta, TestAppContext,
    Window, point, px,
};
use obelus_app::Config;
use obelus_app::test_support::{decide_with_staged_verdict, listed_titles};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::review_filing;
use obelus_protocol::{NewSession, SessionId, Verdict};
use obelusd::test_support::TestDaemon;

const LONG_FILE_PATCH: &str = include_str!("fixtures/long-file.patch");
const TWO_FILES: &str = include_str!("fixtures/two-files.patch");
const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

fn client(daemon: &TestDaemon) -> Client {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket())).unwrap()
}

fn file_patch(daemon: &TestDaemon, title: &str) -> SessionId {
    client(daemon)
        .create(NewSession {
            filing: review_filing(title, "/repos/alpha"),
            snapshot: TWO_FILES.to_owned(),
            description: None,
            attachments: Vec::new(),
        })
        .unwrap()
}

fn start_app(daemon: &TestDaemon, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.executor().allow_parking();
    let config = Config {
        home: daemon.home(),
        user_home: None,
        reconnect_interval: RECONNECT_INTERVAL,
    };
    obelus_app::test_support::start_and_wait_for_window(&config, cx)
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

fn open(cx: &mut TestAppContext, window: AnyWindowHandle, id: &SessionId, title: &str) {
    open_showing(cx, window, id, title, "notes.txt");
}

fn open_showing(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    id: &SessionId,
    title: &str,
    path: &str,
) {
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window).iter().any(|listed| listed == title)
    });
    act(cx, window, |window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    });
    wait_until(cx, window, "the diff is shown", |window, _| {
        window
            .try_find_by_label(&format!("Expand {path}"))
            .is_some()
            || window
                .try_find_by_label(&format!("Collapse {path}"))
                .is_some()
    });
}

fn tick(cx: &mut TestAppContext, window: AnyWindowHandle, path: &str) {
    act(cx, window, |window, cx| {
        let at = window
            .find_by_label(&format!("Reviewed {path}"))
            .bounds()
            .center();
        window.pointer_down(at, MouseButton::Left, cx);
        window.pointer_up(at, MouseButton::Left, cx);
    });
}

fn is_ticked(window: &Window, path: &str) -> Option<bool> {
    window
        .try_find_by_label(&format!("Reviewed {path}"))
        .and_then(|tickbox| tickbox.checked())
}

fn is_collapsed(window: &Window, path: &str) -> bool {
    window
        .try_find_by_label(&format!("Expand {path}"))
        .is_some()
}

fn progress(window: &Window) -> Option<String> {
    window
        .try_find("reviewed-progress")
        .and_then(|progress| progress.label().map(str::to_owned))
}

fn reviewed_marks(window: &Window) -> usize {
    window.find_all("file-reviewed-mark").len()
}

fn announced_tree_rows(window: &Window) -> Vec<String> {
    window
        .find_all_by_role(Role::TreeItem)
        .into_iter()
        .filter_map(|row| row.label().map(str::to_owned))
        .collect()
}

fn announces_no_file_reviewed(window: &Window) -> bool {
    announced_tree_rows(window) == ["src", "queue.rs, modified", "notes.txt, added"]
}

fn shows_src_queue_rs_reviewed(window: &Window) -> bool {
    is_ticked(window, "src/queue.rs") == Some(true)
        && is_ticked(window, "notes.txt") == Some(false)
        && is_collapsed(window, "src/queue.rs")
        && !is_collapsed(window, "notes.txt")
        && reviewed_marks(window) == 1
        && announced_tree_rows(window)
            == ["src", "queue.rs, modified, reviewed", "notes.txt, added"]
        && progress(window).as_deref() == Some("1 / 2 reviewed")
}

fn ticking_a_file_collapses_it_marks_it_and_counts_it(cx: &mut TestAppContext, split: bool) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Ticked");
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Ticked");
    if split {
        act(cx, window, |window, cx| window.click("split-diff", cx));
    }
    wait_until(cx, window, "no file is reviewed yet", |window, _| {
        is_ticked(window, "src/queue.rs") == Some(false)
            && !is_collapsed(window, "src/queue.rs")
            && reviewed_marks(window) == 0
            && announces_no_file_reviewed(window)
            && progress(window).as_deref() == Some("0 / 2 reviewed")
    });

    tick(cx, window, "src/queue.rs");
    wait_until(
        cx,
        window,
        "src/queue.rs is reviewed and collapsed",
        |window, _| shows_src_queue_rs_reviewed(window),
    );

    tick(cx, window, "src/queue.rs");
    wait_until(
        cx,
        window,
        "src/queue.rs is unreviewed and expanded again",
        |window, _| {
            is_ticked(window, "src/queue.rs") == Some(false)
                && !is_collapsed(window, "src/queue.rs")
                && reviewed_marks(window) == 0
                && announces_no_file_reviewed(window)
                && progress(window).as_deref() == Some("0 / 2 reviewed")
        },
    );
}

#[gpui_kit::test]
fn ticking_a_file_in_the_unified_view_collapses_it_marks_it_and_counts_it(cx: &mut TestAppContext) {
    ticking_a_file_collapses_it_marks_it_and_counts_it(cx, false);
}

#[gpui_kit::test]
fn ticking_a_file_in_the_split_view_collapses_it_marks_it_and_counts_it(cx: &mut TestAppContext) {
    ticking_a_file_collapses_it_marks_it_and_counts_it(cx, true);
}

#[gpui_kit::test]
fn reviewed_files_survive_switching_to_another_session_and_back(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let first = file_patch(&daemon, "First");
    let second = file_patch(&daemon, "Second");
    let window = start_app(&daemon, cx);
    open(cx, window, &first, "First");
    tick(cx, window, "src/queue.rs");
    wait_until(cx, window, "src/queue.rs is reviewed", |window, _| {
        shows_src_queue_rs_reviewed(window)
    });

    open(cx, window, &second, "Second");
    wait_until(
        cx,
        window,
        "the second session has no file reviewed",
        |window, _| {
            is_ticked(window, "src/queue.rs") == Some(false)
                && !is_collapsed(window, "src/queue.rs")
                && announces_no_file_reviewed(window)
                && progress(window).as_deref() == Some("0 / 2 reviewed")
        },
    );

    open(cx, window, &first, "First");
    wait_until(
        cx,
        window,
        "the first session still has src/queue.rs reviewed",
        |window, _| shows_src_queue_rs_reviewed(window),
    );
}

#[gpui_kit::test]
fn a_reviewed_file_is_still_announced_reviewed_while_the_tree_is_filtered(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Filtered");
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Filtered");
    tick(cx, window, "src/queue.rs");
    wait_until(cx, window, "src/queue.rs is reviewed", |window, _| {
        shows_src_queue_rs_reviewed(window)
    });

    act(cx, window, |window, cx| {
        window.click("file-filter", cx);
        window.input("queue", cx);
    });

    wait_until(
        cx,
        window,
        "the filtered tree still announces src/queue.rs reviewed",
        |window, _| announced_tree_rows(window) == ["src", "queue.rs, modified, reviewed"],
    );
}

#[gpui_kit::test]
fn a_decided_review_shows_no_reviewed_files(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Decided");
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Decided");
    tick(cx, window, "src/queue.rs");
    wait_until(cx, window, "src/queue.rs is reviewed", |window, _| {
        shows_src_queue_rs_reviewed(window)
    });
    act(cx, window, decide_with_staged_verdict);
    wait_until(cx, window, "the session is decided", |window, _| {
        client_sees_decision(&daemon, &id) && window.try_find("show-done").is_some()
    });

    act(cx, window, |window, cx| window.click("show-done", cx));
    wait_until(cx, window, "Done lists the decided session", |window, _| {
        listed_titles(window)
            .iter()
            .any(|listed| listed == "Decided")
    });
    act(cx, window, |window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    });
    wait_until(
        cx,
        window,
        "the decided diff shows no tickboxes, marks or progress",
        |window, _| {
            window.try_find_by_label("Collapse notes.txt").is_some()
                && is_ticked(window, "src/queue.rs").is_none()
                && reviewed_marks(window) == 0
                && announces_no_file_reviewed(window)
                && progress(window).is_none()
        },
    );
}

fn client_sees_decision(daemon: &TestDaemon, id: &SessionId) -> bool {
    client(daemon)
        .decision(id.clone())
        .unwrap()
        .is_some_and(|decision| decision.ruling.verdict == Verdict::Approved)
}

fn long_file_then_notes(daemon: &TestDaemon, title: &str) -> SessionId {
    client(daemon)
        .create(NewSession {
            filing: review_filing(title, "/repos/alpha"),
            snapshot: format!(
                "{LONG_FILE_PATCH}{}",
                TWO_FILES
                    .split_once("diff --git a/notes.txt")
                    .map(|(_, notes)| format!("diff --git a/notes.txt{notes}"))
                    .unwrap()
            ),
            description: None,
            attachments: Vec::new(),
        })
        .unwrap()
}

fn shows_the_first_file_header_unpinned_at_the_top(window: &Window) -> bool {
    let diff_top = window.find("diff-body").bounds().top();
    let headers = window.find_all_by_label("Collapse src/long.rs");
    let [header] = headers.as_slice() else {
        return false;
    };
    header
        .path()
        .contains(&ElementId::from(("diff-file", 0usize)))
        && header.bounds().top() >= diff_top
}

#[gpui_kit::test]
fn a_session_reopened_with_a_later_file_reviewed_opens_at_its_first_file_header(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let first = long_file_then_notes(&daemon, "First");
    let second = file_patch(&daemon, "Second");
    let window = start_app(&daemon, cx);
    open_showing(cx, window, &first, "First", "src/long.rs");
    act(cx, window, |window, cx| {
        let row = window
            .find_all_by_role(Role::TreeItem)
            .into_iter()
            .find(|row| row.label() == Some("notes.txt, added"))
            .expect("notes.txt is listed in the file tree");
        let at = row.bounds().center();
        window.pointer_down(at, MouseButton::Left, cx);
        window.pointer_up(at, MouseButton::Left, cx);
    });
    wait_until(cx, window, "the diff scrolled to notes.txt", |window, _| {
        is_ticked(window, "notes.txt").is_some()
    });
    tick(cx, window, "notes.txt");
    wait_until(cx, window, "notes.txt is reviewed", |window, _| {
        is_ticked(window, "notes.txt") == Some(true)
    });
    open(cx, window, &second, "Second");

    open_showing(cx, window, &first, "First", "src/long.rs");
    wait_until(cx, window, "notes.txt is still reviewed", |window, _| {
        progress(window).as_deref() == Some("1 / 2 reviewed")
    });

    act(cx, window, |window, _| {
        assert!(
            shows_the_first_file_header_unpinned_at_the_top(window),
            "the first file's header is pinned over the diff, so it reopened scrolled into the file"
        );
    });
}

#[gpui_kit::test]
fn clicking_the_reviewed_tickbox_label_ticks_the_file(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Eye");
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Eye");
    wait_until(cx, window, "no file is reviewed yet", |window, _| {
        progress(window).as_deref() == Some("0 / 2 reviewed")
            && !window.find_all("file-reviewed-label").is_empty()
    });

    act(cx, window, |window, cx| {
        let label = window.find_all("file-reviewed-label")[0].bounds().center();
        window.pointer_down(label, MouseButton::Left, cx);
        window.pointer_up(label, MouseButton::Left, cx);
    });

    wait_until(
        cx,
        window,
        "the file behind the label is reviewed",
        |window, _| progress(window).as_deref() == Some("1 / 2 reviewed"),
    );
}

#[gpui_kit::test]
fn the_reviewed_tickbox_label_stays_clear_of_the_vertical_scrollbar(cx: &mut TestAppContext) {
    let scrollbar_width = Scrollbar::width();
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Clear");
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Clear");
    wait_until(
        cx,
        window,
        "both files have a tickbox label",
        |window, _| window.find_all("file-reviewed-label").len() == 2,
    );

    act(cx, window, |window, _| {
        let diff_right = window.find("diff-body").bounds().right();
        for label in window.find_all("file-reviewed-label") {
            let label_right = label.bounds().right();
            assert!(
                label_right <= diff_right - scrollbar_width,
                "the tickbox label ends at {label_right:?}, under the scrollbar that starts at {:?}",
                diff_right - scrollbar_width
            );
        }
    });
}

#[gpui_kit::test]
fn clicking_a_pinned_file_headers_name_collapses_the_file_and_shows_its_header(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let id = long_file_then_notes(&daemon, "Pinned");
    let window = start_app(&daemon, cx);
    open_showing(cx, window, &id, "Pinned", "src/long.rs");
    act(cx, window, |window, cx| {
        window.scroll(
            "diff-body",
            ScrollDelta::Pixels(point(px(0.), px(-600.))),
            cx,
        );
    });
    wait_until(cx, window, "src/long.rs's header is pinned", |window, _| {
        window.try_find("file-header-toggle").is_some_and(|header| {
            header
                .path()
                .contains(&ElementId::from(("diff-pinned-header", 0usize)))
        })
    });

    act(cx, window, |window, cx| {
        let name = window.find("file-header-toggle").bounds();
        let at = point(name.left() + px(8.), name.center().y);
        window.pointer_down(at, MouseButton::Left, cx);
        window.pointer_up(at, MouseButton::Left, cx);
    });

    wait_until(
        cx,
        window,
        "src/long.rs is collapsed with its own header at the top, followed by notes.txt",
        |window, _| {
            let diff_top = window.find("diff-body").bounds().top();
            let headers = window.find_all_by_label("Expand src/long.rs");
            let [header] = headers.as_slice() else {
                return false;
            };
            header
                .path()
                .contains(&ElementId::from(("diff-file", 0usize)))
                && header.bounds().top() >= diff_top
                && window.try_find_by_label("Collapse notes.txt").is_some()
        },
    );
}
