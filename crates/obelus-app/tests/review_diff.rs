use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, ElementId, MouseButton, Pixels, Point, ScrollDelta,
    TestAppContext, Window, point, px,
};
use obelus_app::Config;
use obelus_app::test_support::listed_titles;
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::review_filing;
use obelus_protocol::{NewSession, SessionId};
use obelusd::test_support::TestDaemon;

const TWO_FILES: &str = include_str!("fixtures/two-files.patch");
const MALFORMED: &str = include_str!("fixtures/malformed.patch");
const WIDE_CONTEXT: &str = include_str!("fixtures/wide-context.patch");
const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

fn file_patch(daemon: &TestDaemon, title: &str, patch: &str) -> SessionId {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(NewSession {
            filing: review_filing(title, "/repos/alpha"),
            snapshot: patch.to_owned(),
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

fn open(cx: &mut TestAppContext, daemon: &TestDaemon, title: &str, patch: &str) -> AnyWindowHandle {
    let id = file_patch(daemon, title, patch);
    let window = start_app(daemon, cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window).iter().any(|listed| listed == title)
    });
    cx.update_window(window, |_, window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })
    .unwrap();
    window
}

fn source_lines(window: &Window) -> Vec<String> {
    window
        .find_all("source")
        .iter()
        .map(|line| line.value().unwrap().to_owned())
        .collect()
}

fn toggle_file(cx: &mut TestAppContext, window: AnyWindowHandle, file: usize) {
    cx.update_window(window, |_, window, cx| {
        window
            .within(("diff-file", file))
            .click("collapse-file", cx);
    })
    .unwrap();
}

const QUEUE_LINES: [&str; 5] = ["fn pending() -> usize {", "    0", "    1", "}", ""];
const NOTES_LINES: [&str; 2] = ["first note", "second note"];

fn lines(files: &[&[&str]]) -> Vec<String> {
    files
        .iter()
        .flat_map(|lines| lines.iter().map(|line| (*line).to_owned()))
        .collect()
}

#[gpui_kit::test]
fn each_file_of_a_patch_renders_on_its_own_and_collapses(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open(cx, &daemon, "Two files", TWO_FILES);

    wait_until(cx, window, "both files are rendered", |window, _| {
        window.try_find_by_label("Collapse src/queue.rs").is_some()
            && window.try_find_by_label("Collapse notes.txt").is_some()
            && source_lines(window) == lines(&[&QUEUE_LINES, &NOTES_LINES])
    });

    toggle_file(cx, window, 1);
    wait_until(cx, window, "notes.txt is collapsed", |window, _| {
        window.try_find_by_label("Expand notes.txt").is_some()
            && source_lines(window) == lines(&[&QUEUE_LINES])
    });

    toggle_file(cx, window, 0);
    wait_until(cx, window, "both files are collapsed", |window, _| {
        window.try_find_by_label("Expand src/queue.rs").is_some() && source_lines(window).is_empty()
    });

    toggle_file(cx, window, 1);
    wait_until(cx, window, "notes.txt is expanded again", |window, _| {
        window.try_find_by_label("Collapse notes.txt").is_some()
            && source_lines(window) == lines(&[&NOTES_LINES])
    });
}

fn click_file_header(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    file: usize,
    at: impl FnOnce(Bounds<Pixels>) -> Point<Pixels>,
) {
    cx.update_window(window, |_, window, cx| {
        let header = window
            .within(("diff-file", file))
            .find("file-header-toggle")
            .bounds();
        let at = at(header);
        window.pointer_down(at, MouseButton::Left, cx);
        window.pointer_up(at, MouseButton::Left, cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn clicking_a_file_header_collapses_the_file_and_clicking_again_expands_it(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let window = open(cx, &daemon, "Two files", TWO_FILES);
    wait_until(cx, window, "both files are rendered", |window, _| {
        source_lines(window) == lines(&[&QUEUE_LINES, &NOTES_LINES])
    });

    click_file_header(cx, window, 1, |header| {
        point(header.left() + px(8.), header.center().y)
    });
    wait_until(cx, window, "notes.txt is collapsed", |window, _| {
        window.try_find_by_label("Expand notes.txt").is_some()
            && source_lines(window) == lines(&[&QUEUE_LINES])
    });

    click_file_header(cx, window, 1, |header| {
        point(header.right() - px(1.), header.top() + px(1.))
    });
    wait_until(cx, window, "notes.txt is expanded again", |window, _| {
        window.try_find_by_label("Collapse notes.txt").is_some()
            && source_lines(window) == lines(&[&QUEUE_LINES, &NOTES_LINES])
    });
}

#[gpui_kit::test]
fn a_file_headers_click_target_spans_the_whole_header_bar(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open(cx, &daemon, "Two files", TWO_FILES);
    wait_until(cx, window, "both files are rendered", |window, _| {
        source_lines(window) == lines(&[&QUEUE_LINES, &NOTES_LINES])
    });

    cx.update_window(window, |_, window, _| {
        for file in 0..2usize {
            let file = window.within(("diff-file", file));
            let target = file.find("file-header-toggle").bounds();
            let bar = file.find("file-header").bounds();
            let chevron = file.find("collapse-file").bounds();
            assert_eq!(target.right(), bar.right(), "the target reaches the bar's right edge");
            assert_eq!(target.left(), bar.left(), "the target starts at the bar's left edge");
            assert!(
                target.left() < chevron.left() && chevron.right() < target.right(),
                "the target {target:?} takes in the chevron {chevron:?}"
            );
            assert!(
                target.top() < chevron.top() && chevron.bottom() < target.bottom(),
                "the target {target:?} spans the bar's padding above and below the chevron {chevron:?}"
            );
        }
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_pending_diff_folds_context_beyond_three_lines_of_a_change(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open(cx, &daemon, "Retries", WIDE_CONTEXT);

    wait_until(
        cx,
        window,
        "only three lines either side of the change are shown",
        |window, _| {
            source_lines(window)
                == [
                    "}",
                    "",
                    "impl Config {",
                    "    pub const DEFAULT_RETRIES: u32 = 3;",
                    "    pub const DEFAULT_RETRIES: u32 = 5;",
                    "",
                    "    pub fn new(socket: PathBuf) -> Self {",
                    "        Self {",
                ]
        },
    );
}

#[gpui_kit::test]
fn a_patch_that_does_not_parse_is_shown_as_text_under_a_banner(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open(cx, &daemon, "Broken", MALFORMED);

    wait_until(cx, window, "the raw patch is shown", |window, _| {
        window.try_find("raw-patch").is_some()
    });
    cx.update_window(window, |_, window, _| {
        let banner = window.find("patch-parse-error");
        assert_eq!(banner.label(), Some("patch line 4: invalid hunk header"));
        assert!(window.try_find("session-unavailable").is_none());
        assert!(source_lines(window).is_empty());
    })
    .unwrap();
}

fn long_file() -> String {
    let added_lines: String = (1..=80)
        .map(|line| format!("+line {line} {}\n", "wide ".repeat(40)))
        .collect();
    format!(
        "diff --git a/src/long.rs b/src/long.rs\nnew file mode 100644\n--- /dev/null\n+++ b/src/long.rs\n@@ -0,0 +1,80 @@\n{added_lines}"
    )
}

fn pinned_header_left(window: &Window) -> Option<Pixels> {
    let headers = window.find_all_by_label("Collapse src/long.rs");
    let [header] = headers.as_slice() else {
        return None;
    };
    let pinned = !header
        .path()
        .contains(&ElementId::from(("diff-file", 0usize)));
    pinned.then(|| header.bounds().left())
}

fn swipe(cx: &mut TestAppContext, window: AnyWindowHandle, x: f32, y: f32) {
    cx.update_window(window, |_, window, cx| {
        window.scroll("diff-body", ScrollDelta::Pixels(point(px(x), px(y))), cx);
    })
    .unwrap();
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_pinned_file_header_holds_still_through_a_sideways_swipe_past_either_edge(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let window = open(cx, &daemon, "Long", &long_file());
    wait_until(cx, window, "the long file is rendered", |window, _| {
        window.try_find_by_label("Collapse src/long.rs").is_some()
    });

    swipe(cx, window, 0., -400.);
    let mut resting = None;
    wait_until(
        cx,
        window,
        "the long file's header is pinned",
        |window, _| {
            resting = pinned_header_left(window);
            resting.is_some()
        },
    );

    for sideways in [2000., -20000., 20000.] {
        swipe(cx, window, sideways, 0.);
        cx.update_window(window, |_, window, _| {
            assert_eq!(
                pinned_header_left(window),
                resting,
                "the pinned header moved after a {sideways}px sideways swipe"
            );
        })
        .unwrap();
    }
}
