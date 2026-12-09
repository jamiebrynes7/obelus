use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::component::ThemeMode;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, App, AppContext, ElementId, TestAppContext, Window, point, px};
use obelus_app::test_support::listed_titles;
use obelus_app::{Appearance, Config};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::{annotate_filing, review_filing};
use obelus_protocol::{NewSession, Ruling, SessionId, Verdict};
use obelusd::test_support::TestDaemon;

const WIDE_CONTEXT: &str = include_str!("fixtures/wide-context.patch");
const EVERY_BLOCK: &str = include_str!("fixtures/every-block.md");
const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

fn client(daemon: &TestDaemon) -> Client {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket())).unwrap()
}

fn file_patch(daemon: &TestDaemon, title: &str, patch: &str) -> SessionId {
    client(daemon)
        .create(NewSession {
            filing: review_filing(title, "/repos/alpha"),
            snapshot: patch.to_owned(),
            description: None,
            attachments: Vec::new(),
        })
        .unwrap()
}

fn file_doc(daemon: &TestDaemon, title: &str, doc: &str) -> SessionId {
    client(daemon)
        .create(NewSession {
            filing: annotate_filing(title, "/repos/alpha"),
            snapshot: doc.to_owned(),
            description: None,
            attachments: Vec::new(),
        })
        .unwrap()
}

fn approve(daemon: &TestDaemon, id: &SessionId) {
    client(daemon)
        .decide(
            id.clone(),
            Ruling {
                verdict: Verdict::Approved,
                comment: None,
                annotations: Vec::new(),
            },
        )
        .unwrap();
}

fn start_app(daemon: &TestDaemon, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.executor().allow_parking();
    let config = Config {
        home: daemon.home(),
        user_home: None,
        reconnect_interval: RECONNECT_INTERVAL,
        appearance: Appearance::Fixed(ThemeMode::Light),
    };
    cx.update(|cx| obelus_app::start(&config, cx)).unwrap()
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

fn act(cx: &mut TestAppContext, window: AnyWindowHandle, act: impl FnOnce(&mut Window, &mut App)) {
    cx.update_window(window, |_, window, cx| act(window, cx))
        .unwrap();
}

fn open(cx: &mut TestAppContext, window: AnyWindowHandle, id: &SessionId, title: &str) {
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window).iter().any(|listed| listed == title)
    });
    act(cx, window, |window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx)
    });
}

fn find(cx: &mut TestAppContext, window: AnyWindowHandle, text: &str) {
    act(cx, window, |window, cx| {
        window.press("cmd-f", cx);
        window.input(text, cx);
    });
}

fn press(cx: &mut TestAppContext, window: AnyWindowHandle, key: &str) {
    act(cx, window, |window, cx| window.press(key, cx));
}

fn match_count(window: &Window) -> Option<String> {
    window
        .try_find("find-count")
        .and_then(|count| count.label().map(str::to_owned))
}

fn counts(window: &Window, expected: &str) -> bool {
    match_count(window).as_deref() == Some(expected)
}

fn source_lines(window: &Window) -> Vec<String> {
    window
        .find_all("source")
        .iter()
        .map(|line| line.value().unwrap().to_owned())
        .collect()
}

fn open_wide_context_review(cx: &mut TestAppContext) -> (TestDaemon, AnyWindowHandle) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Retries", WIDE_CONTEXT);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Retries");
    wait_until(cx, window, "the folded diff is shown", |window, _| {
        source_lines(window).contains(&"impl Config {".to_owned())
    });
    (daemon, window)
}

fn select_source_line(cx: &mut TestAppContext, window: AnyWindowHandle, text: &str) {
    act(cx, window, |window, cx| {
        let line = window
            .find_all("source")
            .into_iter()
            .find(|line| line.value() == Some(text))
            .unwrap_or_else(|| panic!("no source line reads {text:?}"))
            .bounds();
        let across = line.center().y;
        window.drag(
            point(line.left() + px(1.), across),
            point(line.right(), across),
            cx,
        );
    });
}

fn find_bar_shown(window: &Window) -> bool {
    window.try_find("find-bar").is_some()
}

#[gpui_kit::test]
fn cmd_f_opens_a_focused_find_bar_that_counts_matches_on_both_sides_of_a_diff(
    cx: &mut TestAppContext,
) {
    let (_daemon, window) = open_wide_context_review(cx);

    find(cx, window, "DEFAULT_RETRIES: u32");

    wait_until(
        cx,
        window,
        "the old and new lines both match",
        |window, _| counts(window, "1 of 2"),
    );
}

#[gpui_kit::test]
fn a_match_in_folded_context_is_counted_and_unfolded_once_current(cx: &mut TestAppContext) {
    let (_daemon, window) = open_wide_context_review(cx);
    assert!(
        !source_lines_now(cx, window).contains(&"    pub timeout: Duration,".to_owned()),
        "the line starts folded"
    );

    find(cx, window, "TIMEOUT");

    wait_until(
        cx,
        window,
        "both folded matches are counted and the first is unfolded",
        |window, _| {
            counts(window, "1 of 2")
                && source_lines(window).contains(&"    pub timeout: Duration,".to_owned())
        },
    );
}

#[gpui_kit::test]
fn enter_and_cmd_g_step_through_matches_both_ways_and_wrap(cx: &mut TestAppContext) {
    let (_daemon, window) = open_wide_context_review(cx);
    find(cx, window, "timeout");
    wait_until(cx, window, "the first match is current", |window, _| {
        counts(window, "1 of 2")
    });

    for (key, expected) in [
        ("enter", "2 of 2"),
        ("enter", "1 of 2"),
        ("shift-enter", "2 of 2"),
        ("cmd-g", "1 of 2"),
        ("cmd-shift-g", "2 of 2"),
    ] {
        press(cx, window, key);
        wait_until(
            cx,
            window,
            &format!("{key} makes {expected}"),
            |window, _| counts(window, expected),
        );
    }
    wait_until(cx, window, "the second match is unfolded", |window, _| {
        source_lines(window).contains(&"            timeout: Duration::from_secs(30),".to_owned())
    });
}

#[gpui_kit::test]
fn matching_case_drops_matches_that_differ_in_case(cx: &mut TestAppContext) {
    let (_daemon, window) = open_wide_context_review(cx);
    find(cx, window, "Timeout");
    wait_until(cx, window, "case is ignored by default", |window, _| {
        counts(window, "1 of 2")
    });

    act(cx, window, |window, cx| window.click("match-case", cx));

    wait_until(cx, window, "nothing matches in that case", |window, _| {
        counts(window, "No matches")
    });
}

#[gpui_kit::test]
fn escape_closes_the_find_bar_and_cmd_f_reopens_it_with_the_same_text(cx: &mut TestAppContext) {
    let (_daemon, window) = open_wide_context_review(cx);
    find(cx, window, "timeout");
    wait_until(cx, window, "the matches are counted", |window, _| {
        counts(window, "1 of 2")
    });

    press(cx, window, "escape");
    wait_until(cx, window, "the find bar is closed", |window, _| {
        !find_bar_shown(window)
    });

    press(cx, window, "cmd-f");
    wait_until(cx, window, "the find bar finds again", |window, _| {
        counts(window, "1 of 2")
    });
}

#[gpui_kit::test]
fn cmd_f_finds_the_selected_line(cx: &mut TestAppContext) {
    let (_daemon, window) = open_wide_context_review(cx);
    select_source_line(cx, window, "    pub const DEFAULT_RETRIES: u32 = 5;");

    press(cx, window, "cmd-f");

    wait_until(
        cx,
        window,
        "only the selected new line matches",
        |window, _| counts(window, "1 of 1"),
    );
    act(cx, window, |window, _| {
        assert_eq!(
            window.find_by_label("Find").value(),
            Some("    pub const DEFAULT_RETRIES: u32 = 5;")
        )
    });
}

#[gpui_kit::test]
fn cmd_f_reopens_with_the_typed_text_once_a_selection_has_been_found(cx: &mut TestAppContext) {
    let (_daemon, window) = open_wide_context_review(cx);
    select_source_line(cx, window, "    pub const DEFAULT_RETRIES: u32 = 5;");
    find(cx, window, "timeout");
    wait_until(cx, window, "the typed text is found", |window, _| {
        counts(window, "1 of 2")
    });

    press(cx, window, "escape");
    press(cx, window, "cmd-f");

    wait_until(cx, window, "the typed text is found again", |window, _| {
        counts(window, "1 of 2")
    });
}

#[gpui_kit::test]
fn cmd_f_does_nothing_until_a_session_is_open(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = start_app(&daemon, cx);
    wait_until(cx, window, "nothing to review is shown", |window, _| {
        window.try_find("nothing-to-review").is_some()
    });

    press(cx, window, "cmd-f");
    wait_until(cx, window, "a frame is rendered", |_, _| true);
    act(cx, window, |window, _| assert!(!find_bar_shown(window)));

    let id = file_patch(&daemon, "Retries", WIDE_CONTEXT);
    open(cx, window, &id, "Retries");
    press(cx, window, "cmd-f");
    wait_until(cx, window, "the find bar opens", |window, _| {
        find_bar_shown(window)
    });
}

#[gpui_kit::test]
fn cmd_f_still_works_once_the_focused_comment_field_is_gone(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let leaving = file_doc(&daemon, "Leaving", EVERY_BLOCK);
    file_patch(&daemon, "Next", WIDE_CONTEXT);
    let window = start_app(&daemon, cx);
    wait_until(cx, window, "both sessions are listed", |window, _| {
        listed_titles(window).len() == 2
    });
    open(cx, window, &leaving, "Leaving");
    wait_until(cx, window, "the doc is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    });
    act(cx, window, |window, cx| window.click(("block", 1usize), cx));
    wait_until(cx, window, "a comment is being written", |window, _| {
        window.try_find("commenting-block").is_some()
    });

    approve(&daemon, &leaving);
    wait_until(
        cx,
        window,
        "the next session opens in its place",
        |window, _| source_lines(window).contains(&"impl Config {".to_owned()),
    );
    find(cx, window, "timeout");

    wait_until(cx, window, "the find bar opens and finds", |window, _| {
        counts(window, "1 of 2")
    });
}

#[gpui_kit::test]
fn the_find_bar_stays_open_and_finds_again_in_the_next_session_opened(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let review = file_patch(&daemon, "Retries", WIDE_CONTEXT);
    let doc = file_doc(&daemon, "Release plan", EVERY_BLOCK);
    let window = start_app(&daemon, cx);
    open(cx, window, &review, "Retries");
    wait_until(cx, window, "the diff is shown", |window, _| {
        source_lines(window).contains(&"impl Config {".to_owned())
    });
    find(cx, window, "ship");
    wait_until(cx, window, "nothing in the diff says ship", |window, _| {
        counts(window, "No matches")
    });

    open(cx, window, &doc, "Release plan");

    wait_until(cx, window, "the doc's two ships are found", |window, _| {
        counts(window, "1 of 2")
    });
}

#[gpui_kit::test]
fn cmd_f_from_a_comment_field_moves_typing_to_the_find_bar(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_doc(&daemon, "Release plan", EVERY_BLOCK);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Release plan");
    wait_until(cx, window, "the doc is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    });
    act(cx, window, |window, cx| window.click(("block", 1usize), cx));
    wait_until(cx, window, "a comment is being written", |window, _| {
        window.try_find("commenting-block").is_some()
    });

    find(cx, window, "ship");

    wait_until(cx, window, "the find bar took the typing", |window, _| {
        counts(window, "1 of 2")
    });
}

#[gpui_kit::test]
fn enter_steps_through_the_matches_of_a_doc(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_doc(&daemon, "Release plan", EVERY_BLOCK);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Release plan");
    wait_until(cx, window, "the doc is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    });
    find(cx, window, "ship");
    wait_until(cx, window, "the first match is current", |window, _| {
        counts(window, "1 of 2")
    });

    press(cx, window, "enter");

    wait_until(cx, window, "the second match is current", |window, _| {
        counts(window, "2 of 2")
    });
}

#[gpui_kit::test]
fn cmd_f_finds_in_a_decided_diff(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_patch(&daemon, "Retries", WIDE_CONTEXT);
    approve(&daemon, &id);
    let window = start_app(&daemon, cx);
    wait_until(cx, window, "Done is offered", |window, _| {
        window.try_find("show-done").is_some()
    });
    act(cx, window, |window, cx| window.click("show-done", cx));
    open(cx, window, &id, "Retries");
    wait_until(cx, window, "the decided diff is shown", |window, _| {
        source_lines(window).contains(&"impl Config {".to_owned())
    });

    find(cx, window, "timeout");

    wait_until(cx, window, "the matches are counted", |window, _| {
        counts(window, "1 of 2")
    });
}

#[gpui_kit::test]
fn cmd_f_finds_the_rendered_text_of_a_doc(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_doc(&daemon, "Release plan", EVERY_BLOCK);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Release plan");
    wait_until(cx, window, "the doc is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    });

    find(cx, window, "queue before");

    wait_until(
        cx,
        window,
        "the emphasis markers are not part of the text found",
        |window, _| counts(window, "1 of 1"),
    );

    act(cx, window, |window, cx| {
        window.press("cmd-a", cx);
        window.input("SHIP", cx);
    });
    wait_until(
        cx,
        window,
        "both blocks that say ship match",
        |window, _| counts(window, "1 of 2"),
    );
}

#[gpui_kit::test]
fn find_reaches_the_text_of_each_table_cell(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_doc(&daemon, "Release plan", EVERY_BLOCK);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Release plan");
    wait_until(cx, window, "the doc is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    });

    find(cx, window, "ada");

    wait_until(cx, window, "the cell's text matches", |window, _| {
        counts(window, "1 of 1")
    });
}

#[gpui_kit::test]
fn the_current_match_of_a_long_doc_is_scrolled_into_view(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let paragraphs: Vec<String> = (1..=60).map(|n| format!("Paragraph {n}.")).collect();
    let doc = format!("{}\n\nThe needle is here.\n", paragraphs.join("\n\n"));
    let id = file_doc(&daemon, "Haystack", &doc);
    let window = start_app(&daemon, cx);
    open(cx, window, &id, "Haystack");
    wait_until(cx, window, "the doc is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    });
    let needle_block = ElementId::from(("block", 60usize));
    act(cx, window, |window, _| {
        assert!(
            !shown_within_the_doc(window, &needle_block),
            "the needle starts below the fold"
        )
    });

    find(cx, window, "needle");

    wait_until(
        cx,
        window,
        "the needle is scrolled into view",
        |window, _| counts(window, "1 of 1") && shown_within_the_doc(window, &needle_block),
    );
}

fn shown_within_the_doc(window: &Window, block: &ElementId) -> bool {
    let doc = window.find("markdown-doc").bounds();
    let block = window.find(block.clone()).bounds();
    block.top() >= doc.top() && block.bottom() <= doc.bottom()
}

fn source_lines_now(cx: &mut TestAppContext, window: AnyWindowHandle) -> Vec<String> {
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        source_lines(window)
    })
    .unwrap()
}
