use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, App, AppContext, TestAppContext, Window};
use obelus_app::test_support::{listed_titles, session_row_id, start_app, wait_until};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::review_session;
use obelus_protocol::{NewSession, Ruling, SessionId, Verdict};
use obelusd::test_support::TestDaemon;

const DESCRIPTION: &str = "# Why\n\nStart with *`a.txt`*.\n";
const DESCRIPTION_READ_ALOUD: &str = "Why Start with a.txt.";

fn client(daemon: &TestDaemon) -> Client {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket())).unwrap()
}

fn file(daemon: &TestDaemon, title: &str, description: Option<&str>) -> SessionId {
    client(daemon)
        .create(NewSession {
            description: description.map(|description| description.parse().unwrap()),
            ..review_session(title, "/repos/alpha")
        })
        .unwrap()
}

fn act(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    action: impl FnOnce(&mut Window, &mut App),
) {
    cx.update_window(window, |_, window, cx| action(window, cx))
        .unwrap();
}

fn open(cx: &mut TestAppContext, window: AnyWindowHandle, title: &str, id: &SessionId) {
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window).iter().any(|listed| listed == title)
    });
    act(cx, window, |window, cx| {
        window.click(session_row_id(id), cx);
    });
    wait_until(cx, window, "the session's diff is shown", |window, _| {
        window
            .try_find("session-title")
            .is_some_and(|shown| shown.label() == Some(title))
            && window.try_find_by_label("Collapse a.txt").is_some()
    });
}

fn shown_description(window: &Window) -> Option<String> {
    window
        .try_find("review-description-text")
        .filter(|text| text.visible())
        .map(|text| text.label().unwrap().to_owned())
}

#[gpui_kit::test]
fn a_review_shows_its_description_above_the_diff_and_it_collapses(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file(&daemon, "Described", Some(DESCRIPTION));
    let window = start_app(daemon.home(), cx);
    open(cx, window, "Described", &id);

    wait_until(cx, window, "the description is shown", |window, _| {
        shown_description(window).as_deref() == Some(DESCRIPTION_READ_ALOUD)
    });

    act(cx, window, |window, cx| {
        window.click("toggle-review-description", cx);
    });
    wait_until(cx, window, "the description is collapsed", |window, _| {
        shown_description(window).is_none()
            && window.try_find_by_label("Show description").is_some()
            && window.try_find_by_label("Collapse a.txt").is_some()
    });

    act(cx, window, |window, cx| {
        window.click("toggle-review-description", cx);
    });
    wait_until(cx, window, "the description is shown again", |window, _| {
        shown_description(window).as_deref() == Some(DESCRIPTION_READ_ALOUD)
            && window.try_find_by_label("Hide description").is_some()
    });
}

#[gpui_kit::test]
fn a_collapsed_description_opens_expanded_when_its_review_is_opened_again(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let first = file(&daemon, "First", Some(DESCRIPTION));
    let second = file(&daemon, "Second", Some(DESCRIPTION));
    let window = start_app(daemon.home(), cx);
    open(cx, window, "First", &first);
    act(cx, window, |window, cx| {
        window.click("toggle-review-description", cx);
    });
    wait_until(cx, window, "the description is collapsed", |window, _| {
        shown_description(window).is_none()
    });

    open(cx, window, "Second", &second);
    open(cx, window, "First", &first);

    wait_until(cx, window, "the description is shown again", |window, _| {
        shown_description(window).as_deref() == Some(DESCRIPTION_READ_ALOUD)
    });
}

#[gpui_kit::test]
fn a_review_without_a_description_shows_no_description_panel(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file(&daemon, "Undescribed", None);
    let window = start_app(daemon.home(), cx);
    open(cx, window, "Undescribed", &id);

    act(cx, window, |window, _| {
        assert!(window.try_find("review-description").is_none());
    });
}

#[gpui_kit::test]
fn a_decided_review_still_shows_its_description(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file(&daemon, "Described", Some(DESCRIPTION));
    client(&daemon)
        .decide(
            id.clone(),
            Ruling {
                verdict: Verdict::Approved,
                comment: None,
                annotations: vec![],
            },
        )
        .unwrap();
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the Done row is offered", |window, _| {
        window.try_find("show-done").is_some()
    });
    act(cx, window, |window, cx| window.click("show-done", cx));
    open(cx, window, "Described", &id);

    wait_until(cx, window, "the description is shown", |window, _| {
        shown_description(window).as_deref() == Some(DESCRIPTION_READ_ALOUD)
    });
}

#[gpui_kit::test]
fn clicking_the_description_header_collapses_and_expands_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file(&daemon, "Described", Some(DESCRIPTION));
    let window = start_app(daemon.home(), cx);
    open(cx, window, "Described", &id);
    wait_until(cx, window, "the description is shown", |window, _| {
        shown_description(window).as_deref() == Some(DESCRIPTION_READ_ALOUD)
    });

    act(cx, window, |window, cx| {
        window.click("review-description-header", cx);
    });
    wait_until(cx, window, "the description is collapsed", |window, _| {
        shown_description(window).is_none()
            && window.try_find_by_label("Show description").is_some()
    });

    act(cx, window, |window, cx| {
        window.click("review-description-header", cx);
    });
    wait_until(cx, window, "the description is shown again", |window, _| {
        shown_description(window).as_deref() == Some(DESCRIPTION_READ_ALOUD)
            && window.try_find_by_label("Hide description").is_some()
    });
}

#[gpui_kit::test]
fn clicking_the_description_text_leaves_it_shown(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file(&daemon, "Described", Some(DESCRIPTION));
    let window = start_app(daemon.home(), cx);
    open(cx, window, "Described", &id);
    wait_until(cx, window, "the description is shown", |window, _| {
        shown_description(window).as_deref() == Some(DESCRIPTION_READ_ALOUD)
    });

    act(cx, window, |window, cx| {
        window.click("review-description-text", cx);
    });
    cx.run_until_parked();

    act(cx, window, |window, cx| {
        window.render_frame(cx);
        assert_eq!(
            shown_description(window).as_deref(),
            Some(DESCRIPTION_READ_ALOUD)
        );
    });
}
