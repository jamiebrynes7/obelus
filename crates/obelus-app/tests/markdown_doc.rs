use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::base::test_support;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, App, AppContext, ElementId, Role, TestAppContext, Window};
use obelus_app::Config;
use obelus_client::Client;
use obelus_protocol::test_support::{annotate_filing, review_session};
use obelus_protocol::{NewSession, SessionId};
use obelusd::test_support::TestDaemon;

const EVERY_BLOCK: &str = include_str!("fixtures/every-block.md");
const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

fn file_doc(daemon: &TestDaemon, title: &str, snapshot: &str) -> SessionId {
    Client::connect(&daemon.home().socket())
        .unwrap()
        .create(NewSession {
            filing: annotate_filing(title, "/repos/alpha"),
            snapshot: snapshot.to_owned(),
        })
        .unwrap()
}

fn start_app(daemon: &TestDaemon, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.executor().allow_parking();
    let config = Config {
        home: daemon.home(),
        reconnect_interval: RECONNECT_INTERVAL,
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

fn click(cx: &mut TestAppContext, window: AnyWindowHandle, id: &SessionId) {
    cx.update_window(window, |_, window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })
    .unwrap();
}

fn rendered_blocks(window: &Window) -> Vec<(Role, String)> {
    let Some(doc) = window.try_find("markdown-doc") else {
        return Vec::new();
    };
    let painted = test_support::texts(window);
    window
        .elements()
        .into_iter()
        .filter(|element| {
            element.path().starts_with(doc.path()) && element.path().len() == doc.path().len() + 1
        })
        .map(|element| {
            let text: Vec<&str> = painted
                .iter()
                .filter(|text| text.path().starts_with(element.path()))
                .map(|text| text.text().trim())
                .filter(|text| !text.is_empty())
                .collect();
            (element.role().unwrap(), text.join(" "))
        })
        .collect()
}

fn block(role: Role, painted: &str) -> (Role, String) {
    (role, painted.to_owned())
}

#[gpui_kit::test]
fn selecting_an_annotate_session_renders_each_block_of_its_doc(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file_doc(&daemon, "Release plan", EVERY_BLOCK);
    let window = start_app(&daemon, cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        window.try_find_by_label("Release plan").is_some()
    });

    click(cx, window, &id);

    wait_until(cx, window, "the doc is rendered", |window, _| {
        !rendered_blocks(window).is_empty()
    });
    cx.update_window(window, |_, window, _| {
        assert_eq!(
            rendered_blocks(window),
            [
                block(Role::Heading, "Release plan"),
                block(Role::Paragraph, "Ship the queue before the diff view."),
                block(Role::ListItem, "File sessions"),
                block(Role::ListItem, "Decide them"),
                block(Role::Code, "fn main() {}"),
                block(Role::Table, "Step Owner Cut Ada"),
                block(Role::Blockquote, "Nothing ships on a Friday."),
            ]
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn selecting_another_session_replaces_the_doc(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let first = file_doc(&daemon, "First", "# First doc\n");
    let second = file_doc(&daemon, "Second", "# Second doc\n\nMore.\n");
    let window = start_app(&daemon, cx);
    wait_until(cx, window, "the sessions are listed", |window, _| {
        window.try_find_by_label("Second").is_some()
    });

    click(cx, window, &first);
    wait_until(cx, window, "the first doc is rendered", |window, _| {
        rendered_blocks(window) == [block(Role::Heading, "First doc")]
    });

    click(cx, window, &second);
    wait_until(cx, window, "the second doc is rendered", |window, _| {
        rendered_blocks(window)
            == [
                block(Role::Heading, "Second doc"),
                block(Role::Paragraph, "More."),
            ]
    });
}

#[gpui_kit::test]
fn nothing_is_shown_until_a_session_is_opened(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    file_doc(&daemon, "Release plan", EVERY_BLOCK);
    let window = start_app(&daemon, cx);

    wait_until(cx, window, "the session is listed", |window, _| {
        window.try_find_by_label("Release plan").is_some()
    });

    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("no-open-session").is_some());
        assert!(rendered_blocks(window).is_empty());
    })
    .unwrap();
}

#[gpui_kit::test]
fn opening_a_review_session_shows_its_patch_as_raw_text(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = Client::connect(&daemon.home().socket())
        .unwrap()
        .create(review_session("A change", "/repos/alpha"))
        .unwrap();
    let window = start_app(&daemon, cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        window.try_find_by_label("A change").is_some()
    });

    click(cx, window, &id);

    wait_until(cx, window, "the patch is shown", |window, _| {
        window.try_find("raw-patch").is_some()
    });
    cx.update_window(window, |_, window, _| {
        assert!(rendered_blocks(window).is_empty());
    })
    .unwrap();
}
