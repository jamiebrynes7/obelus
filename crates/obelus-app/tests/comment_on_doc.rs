mod listed_sessions;

use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::component::ThemeMode;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, ElementId, ScrollDelta, TestAppContext, Window, point, px,
};
use listed_sessions::listed_titles;
use obelus_app::test_support::choose_verdict;
use obelus_app::{Appearance, Config};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::annotate_filing;
use obelus_protocol::{NewSession, Ruling, SessionId, Verdict};
use obelusd::test_support::TestDaemon;
use serde_json::json;

const EVERY_BLOCK: &str = include_str!("fixtures/every-block.md");
const PARAGRAPH: usize = 1;
const SECOND_LIST_ITEM: usize = 3;
const CODE: usize = 4;
const TABLE: usize = 5;
const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

fn start_annotating(
    daemon: &TestDaemon,
    snapshot: &str,
    cx: &mut TestAppContext,
) -> (AnyWindowHandle, SessionId) {
    let id = Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(NewSession {
            filing: annotate_filing("Release plan", "/repos/alpha"),
            snapshot: snapshot.to_owned(),
            description: None,
        })
        .unwrap();
    cx.executor().allow_parking();
    let config = Config {
        home: daemon.home(),
        reconnect_interval: RECONNECT_INTERVAL,
        appearance: Appearance::Fixed(ThemeMode::Light),
    };
    let window = cx.update(|cx| obelus_app::start(&config, cx)).unwrap();
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window)
            .iter()
            .any(|listed| listed == "Release plan")
    });
    act(cx, window, |window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    });
    wait_until(cx, window, "the doc is rendered", |window, _| {
        window.try_find(("block", 0usize)).is_some()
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

fn click_block(cx: &mut TestAppContext, window: AnyWindowHandle, block: usize) {
    act(cx, window, |window, cx| window.click(("block", block), cx));
    cx.run_until_parked();
}

fn has_comment_box(window: &Window, annotation: usize) -> bool {
    let scope = ElementId::from(("annotation", annotation));
    window
        .find_all("annotation-comment")
        .iter()
        .any(|comment_box| comment_box.path().contains(&scope))
}

fn comment_box_count(window: &Window) -> usize {
    window.find_all("annotation-comment").len()
}

fn open_comment_on(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    block: usize,
    annotation: usize,
) {
    click_block(cx, window, block);
    wait_until(cx, window, "the comment box is shown", |window, _| {
        has_comment_box(window, annotation)
    });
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

fn click_in_comment(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    annotation: usize,
    button: &'static str,
) {
    act(cx, window, |window, cx| {
        window.within(("annotation", annotation)).click(button, cx);
    });
    cx.run_until_parked();
}

fn comment_on(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    block: usize,
    annotation: usize,
    comment: &str,
) {
    open_comment_on(cx, window, block, annotation);
    type_comment(cx, window, annotation, comment);
    click_in_comment(cx, window, annotation, "save-annotation");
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

#[gpui_kit::test]
fn comments_added_edited_and_removed_on_blocks_reach_the_decision_as_last_left(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let (window, id) = start_annotating(&daemon, EVERY_BLOCK, cx);
    comment_on(cx, window, PARAGRAPH, 0, "say why");
    comment_on(cx, window, CODE, 1, "use the 2024 edition");
    comment_on(cx, window, TABLE, 2, "who signs off?");

    click_in_comment(cx, window, 1, "edit-annotation");
    act(cx, window, |window, cx| {
        window.within(("annotation", 1usize)).input(", please", cx);
    });
    click_in_comment(cx, window, 1, "save-annotation");
    click_in_comment(cx, window, 2, "remove-annotation");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id),
        json!({
            "decision": "changes_requested",
            "annotations": [
                {
                    "file": "/repos/alpha/doc.md",
                    "lines": [3, 3],
                    "quote": "Ship the queue *before* the diff view.",
                    "comment": "say why",
                },
                {
                    "file": "/repos/alpha/doc.md",
                    "lines": [8, 10],
                    "quote": "```rust\nfn main() {}\n```",
                    "comment": "use the 2024 edition, please",
                },
            ],
        })
    );
}

#[gpui_kit::test]
fn a_comment_opens_beneath_the_block_clicked(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);

    open_comment_on(cx, window, SECOND_LIST_ITEM, 0);

    act(cx, window, |window, _| {
        let item = window.find(("block", SECOND_LIST_ITEM)).bounds();
        let comment = window.find(("annotation", 0usize)).bounds();
        let next = window.find(("block", CODE)).bounds();
        assert!(item.bottom() <= comment.top() && comment.bottom() <= next.top());
    });
}

fn commenting_blocks(window: &Window) -> Vec<usize> {
    (0..7)
        .filter(|block| {
            window
                .find_all("commenting-block")
                .iter()
                .any(|commenting| {
                    commenting
                        .path()
                        .contains(&ElementId::from(("block", *block)))
                })
        })
        .collect()
}

#[gpui_kit::test]
fn a_block_shows_as_being_commented_on_while_its_comment_is_unsaved(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, EVERY_BLOCK, cx);
    comment_on(cx, window, PARAGRAPH, 0, "say why");

    open_comment_on(cx, window, CODE, 1);
    act(cx, window, |window, _| {
        assert_eq!(commenting_blocks(window), [CODE])
    });

    type_comment(cx, window, 1, "pin it");
    click_in_comment(cx, window, 1, "save-annotation");
    wait_until(
        cx,
        window,
        "no block shows as being commented on",
        |window, _| commenting_blocks(window).is_empty(),
    );
}

#[gpui_kit::test]
fn a_blank_comment_box_moves_to_the_next_block_clicked(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, id) = start_annotating(&daemon, EVERY_BLOCK, cx);
    open_comment_on(cx, window, PARAGRAPH, 0);

    click_block(cx, window, CODE);
    act(cx, window, |window, _| {
        assert_eq!(comment_box_count(window), 1)
    });
    type_comment(cx, window, 0, "why rust?");
    click_in_comment(cx, window, 0, "save-annotation");
    request_changes(cx, window);

    assert_eq!(
        decision_json(&daemon, &id)["annotations"],
        json!([{
            "file": "/repos/alpha/doc.md",
            "lines": [8, 10],
            "quote": "```rust\nfn main() {}\n```",
            "comment": "why rust?",
        }])
    );
}

#[gpui_kit::test]
fn a_horizontal_rule_takes_no_comment(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, "Before.\n\n---\n\nAfter.\n", cx);

    click_block(cx, window, 1);

    act(cx, window, |window, _| {
        assert_eq!(comment_box_count(window), 0)
    });
}

#[gpui_kit::test]
fn choosing_a_verdict_with_an_unsaved_block_comment_scrolls_back_to_it(cx: &mut TestAppContext) {
    const DEEP_BLOCK: usize = 45;
    let daemon = TestDaemon::start();
    let long_doc: String = (1..=60).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let (window, id) = start_annotating(&daemon, &long_doc, cx);
    for block in 0..3 {
        comment_on(cx, window, block, block, "saved");
    }
    let in_view = |window: &Window, id: ElementId| {
        let doc = window.find("markdown-doc").bounds();
        let shown = window.find(id).bounds();
        doc.top() <= shown.top() && shown.bottom() <= doc.bottom()
    };
    let scroll_doc = |cx: &mut TestAppContext, by: f32| {
        act(cx, window, |window, cx| {
            window.scroll(
                "markdown-doc",
                ScrollDelta::Pixels(point(px(0.), px(by))),
                cx,
            );
        });
    };
    while !cx
        .update_window(window, |_, window, _| {
            in_view(window, ElementId::from(("block", DEEP_BLOCK)))
        })
        .unwrap()
    {
        scroll_doc(cx, -200.);
    }
    open_comment_on(cx, window, DEEP_BLOCK, 3);
    type_comment(cx, window, 3, "too long");
    scroll_doc(cx, 10_000.);
    wait_until(cx, window, "the comment is scrolled away", |window, _| {
        !in_view(window, ElementId::from(("annotation", 3usize)))
    });

    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });

    wait_until(
        cx,
        window,
        "the comment is scrolled back into view",
        |window, _| in_view(window, ElementId::from(("annotation", 3usize))),
    );
    act(cx, window, |window, cx| window.input(", cut it", cx));
    click_in_comment(cx, window, 3, "save-annotation");
    request_changes(cx, window);
    assert_eq!(
        decision_json(&daemon, &id)["annotations"][3]["comment"],
        json!("too long, cut it")
    );
}

#[gpui_kit::test]
fn following_a_link_in_a_block_opens_no_comment(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let (window, _) = start_annotating(&daemon, "[the spec](https://example.com/spec)\n", cx);

    act(cx, window, |window, cx| {
        let block = window.find(("block", 0usize)).bounds();
        window.click_at(
            ("block", 0usize),
            point(px(10.), block.size.height / 2.),
            cx,
        );
    });
    cx.run_until_parked();

    act(cx, window, |window, _| {
        assert_eq!(comment_box_count(window), 0)
    });
}
