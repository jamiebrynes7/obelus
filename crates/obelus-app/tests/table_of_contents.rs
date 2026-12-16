use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, App, AppContext, ElementId, Role, TestAppContext, Window};
use obelus_app::Config;
use obelus_app::test_support::{AnnotationId, listed_titles};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::{annotate_filing, review_filing};
use obelus_protocol::{NewSession, SessionId};
use obelusd::test_support::TestDaemon;

const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);
const SECTIONED: &str = "# Plan\n\nIntro.\n\n## Scope\n\nWhat ships.\n\n### Later\n\nWhat waits.\n";
const TWO_FILES: &str = include_str!("fixtures/two-files.patch");

fn file(daemon: &TestDaemon, session: NewSession) -> SessionId {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(session)
        .unwrap()
}

fn file_doc(daemon: &TestDaemon, title: &str, snapshot: &str) -> SessionId {
    file(
        daemon,
        NewSession {
            filing: annotate_filing(title, "/repos/alpha"),
            snapshot: snapshot.to_owned(),
            description: None,
            attachments: Vec::new(),
        },
    )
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
    cx.run_until_parked();
}

fn open(cx: &mut TestAppContext, window: AnyWindowHandle, id: &SessionId, title: &str) {
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window).iter().any(|listed| listed == title)
    });
    act(cx, window, |window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx)
    });
}

fn open_doc(cx: &mut TestAppContext, daemon: &TestDaemon, snapshot: &str) -> AnyWindowHandle {
    let id = file_doc(daemon, "Release plan", snapshot);
    let window = start_app(daemon, cx);
    open(cx, window, &id, "Release plan");
    wait_until(cx, window, "the doc is rendered", |window, _| {
        window.try_find(("block", 0usize)).is_some()
    });
    window
}

fn contents_entries(window: &Window) -> Option<Vec<String>> {
    let contents = window
        .find_all_by_role(Role::List)
        .into_iter()
        .find(|list| list.label() == Some("Contents"))?;
    let entries = window
        .find_all_by_role(Role::ListItem)
        .into_iter()
        .filter(|entry| entry.path().starts_with(contents.path()))
        .map(|entry| entry.label().unwrap_or_default().to_owned())
        .collect();
    Some(entries)
}

fn commented_entries(window: &Window) -> Vec<usize> {
    window
        .find_all("commented-section")
        .iter()
        .filter_map(|mark| {
            mark.path().iter().find_map(|id| match id {
                ElementId::NamedInteger(name, block) if name == "contents-entry" => {
                    Some(*block as usize)
                }
                _ => None,
            })
        })
        .collect()
}

#[gpui_kit::test]
fn an_annotate_session_lists_its_headings_as_contents(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_doc(cx, &daemon, SECTIONED);

    act(cx, window, |window, _| {
        assert_eq!(
            contents_entries(window).unwrap(),
            ["Plan", "Scope", "Later"]
        );
    });
}

#[gpui_kit::test]
fn a_doc_without_headings_says_it_has_none(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = open_doc(cx, &daemon, "Just a paragraph.\n");

    act(cx, window, |window, _| {
        assert!(window.try_find("no-headings").is_some());
    });
}

#[gpui_kit::test]
fn clicking_an_entry_scrolls_its_heading_to_the_top_of_the_doc(cx: &mut TestAppContext) {
    const FAR_HEADING: usize = 61;
    let daemon = TestDaemon::start();
    let filler: String = (1..=60).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let window = open_doc(
        cx,
        &daemon,
        &format!("# Start\n\n{filler}## Far away\n\n{filler}"),
    );
    let heading_at_top = |window: &Window| {
        let doc = window.find("markdown-doc").bounds();
        let heading = window.find(("block", FAR_HEADING)).bounds();
        doc.top() <= heading.top() && heading.top() <= doc.top() + doc.size.height / 4.
    };
    act(cx, window, |window, _| assert!(!heading_at_top(window)));

    act(cx, window, |window, cx| {
        window.click(("contents-entry", FAR_HEADING), cx)
    });

    wait_until(
        cx,
        window,
        "the heading is scrolled to the top",
        |window, _| heading_at_top(window),
    );
}

#[gpui_kit::test]
fn an_entry_is_marked_while_its_section_carries_a_comment(cx: &mut TestAppContext) {
    const WHAT_SHIPS: usize = 3;
    let daemon = TestDaemon::start();
    let window = open_doc(cx, &daemon, SECTIONED);

    act(cx, window, |window, cx| {
        window.click(("block", WHAT_SHIPS), cx)
    });
    wait_until(cx, window, "the comment box is shown", |window, _| {
        window.try_find("annotation-comment").is_some()
    });
    act(cx, window, |window, _| {
        assert_eq!(commented_entries(window), [2]);
        assert_eq!(
            contents_entries(window).unwrap(),
            ["Plan", "Scope, commented", "Later"]
        );
    });

    act(cx, window, |window, cx| {
        window
            .within(AnnotationId::Drafted(0))
            .click("cancel-annotation", cx)
    });
    wait_until(cx, window, "no entry is marked", |window, _| {
        commented_entries(window).is_empty()
    });
}

#[gpui_kit::test]
fn hiding_the_contents_hides_the_file_tree_of_a_diff_too(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let diff = file(
        &daemon,
        NewSession {
            filing: review_filing("Tighten socket handling", "/repos/alpha"),
            snapshot: TWO_FILES.to_owned(),
            description: None,
            attachments: Vec::new(),
        },
    );
    let window = open_doc(cx, &daemon, SECTIONED);

    act(cx, window, |window, cx| {
        window.click("hide-table-of-contents", cx)
    });
    wait_until(cx, window, "the contents are hidden", |window, _| {
        window.try_find("show-table-of-contents").is_some() && contents_entries(window).is_none()
    });
    open(cx, window, &diff, "Tighten socket handling");

    wait_until(cx, window, "the file tree is hidden", |window, _| {
        window.try_find("show-file-tree").is_some()
    });
}
