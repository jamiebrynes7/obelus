use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, App, AppContext, TestAppContext, VisualTestContext, Window};
use obelus_app::Config;
use obelus_app::test_support::{
    READ_AFTER, is_row_menu_open, listed_read_titles, listed_row, listed_titles,
    listed_unread_titles, open_row_menu, pick_row_menu_item, row_menu_items,
};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::annotate_session;
use obelus_protocol::{Home, Ruling, SessionId, Verdict};
use obelusd::test_support::TestDaemon;

const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

fn client(daemon: &TestDaemon) -> Client {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket())).unwrap()
}

fn file(daemon: &TestDaemon, title: &str) -> SessionId {
    client(daemon)
        .create(annotate_session(title, "/repo"))
        .unwrap()
}

fn read_at_in_daemon(daemon: &TestDaemon, id: &SessionId) -> Option<jiff::Timestamp> {
    client(daemon)
        .list()
        .unwrap()
        .into_iter()
        .find(|session| session.metadata.id == *id)
        .unwrap()
        .read_at
}

fn start_app(home: Home, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.executor().allow_parking();
    let config = Config {
        home,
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

fn act<R>(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    action: impl FnOnce(&mut Window, &mut App) -> R,
) -> R {
    cx.update_window(window, |_, window, cx| action(window, cx))
        .unwrap()
}

fn offered_by_menu_of(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    title: &str,
) -> Vec<String> {
    act(cx, window, |window, cx| open_row_menu(window, cx, title));
    wait_until(cx, window, "the row's menu is open", |window, _| {
        is_row_menu_open(window)
    });
    act(cx, window, |window, _| row_menu_items(window))
}

fn menu_opens_on_right_click(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    title: &str,
) -> bool {
    act(cx, window, |window, cx| open_row_menu(window, cx, title));
    cx.run_until_parked();
    let opened = act(cx, window, |window, cx| {
        window.render_frame(cx);
        is_row_menu_open(window)
    });
    act(cx, window, |window, cx| window.press("escape", cx));
    cx.run_until_parked();
    opened
}

fn pick(cx: &mut TestAppContext, window: AnyWindowHandle, label: &str) {
    act(cx, window, |window, cx| {
        pick_row_menu_item(window, cx, label)
    });
}

#[gpui_kit::test]
fn a_pending_session_is_unread_until_marked_read_from_its_menu_and_back(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file(&daemon, "Spec");
    let window = start_app(daemon.home().clone(), cx);
    wait_until(cx, window, "the session is listed unread", |window, _| {
        listed_unread_titles(window) == ["Spec"]
    });
    assert!(act(cx, window, |window, _| {
        window.try_find_by_label("Spec, unread").is_some()
    }));
    assert!(menu_opens_on_right_click(cx, window, "Spec"));

    let offered_unread = offered_by_menu_of(cx, window, "Spec");
    pick(cx, window, "Mark as Read");
    wait_until(cx, window, "the session is listed read", |window, _| {
        listed_read_titles(window) == ["Spec"] && listed_unread_titles(window).is_empty()
    });
    assert!(act(cx, window, |window, _| {
        window.try_find_by_label("Spec").is_some()
    }));
    let read_at = read_at_in_daemon(&daemon, &id);
    let offered_read = offered_by_menu_of(cx, window, "Spec");
    pick(cx, window, "Mark as Unread");
    wait_until(
        cx,
        window,
        "the session is listed unread again",
        |window, _| listed_unread_titles(window) == ["Spec"],
    );

    assert_eq!(offered_unread, ["Mark as Read"]);
    assert!(read_at.is_some());
    assert_eq!(offered_read, ["Mark as Unread"]);
    assert_eq!(read_at_in_daemon(&daemon, &id), None);
}

#[gpui_kit::test]
fn a_session_marked_read_elsewhere_is_listed_read(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file(&daemon, "Spec");
    let window = start_app(daemon.home().clone(), cx);
    wait_until(cx, window, "the session is listed unread", |window, _| {
        listed_unread_titles(window) == ["Spec"]
    });

    client(&daemon).mark(id, true).unwrap();

    wait_until(cx, window, "the session is listed read", |window, _| {
        listed_read_titles(window) == ["Spec"] && listed_unread_titles(window).is_empty()
    });
}

#[gpui_kit::test]
fn a_decided_session_has_no_read_marker_or_menu(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file(&daemon, "Spec");
    client(&daemon)
        .decide(
            id,
            Ruling {
                verdict: Verdict::Approved,
                comment: None,
                annotations: Vec::new(),
            },
        )
        .unwrap();
    let window = start_app(daemon.home().clone(), cx);
    wait_until(cx, window, "Done is offered", |window, _| {
        window.try_find("show-done").is_some()
    });
    act(cx, window, |window, cx| window.click("show-done", cx));
    wait_until(cx, window, "Done lists the session", |window, _| {
        listed_titles(window) == ["Spec"]
    });

    let markers = act(cx, window, |window, _| {
        (listed_read_titles(window), listed_unread_titles(window))
    });

    assert_eq!(markers, (Vec::<String>::new(), Vec::<String>::new()));
    assert!(!menu_opens_on_right_click(cx, window, "Spec"));
}

const REST_OF_READ_AFTER: Duration = Duration::from_millis(100);
const JUST_UNDER_READ_AFTER: Duration = READ_AFTER.saturating_sub(REST_OF_READ_AFTER);
const READ_AFTER_AND_MORE: Duration = READ_AFTER.saturating_mul(2);

fn make_key(cx: &mut TestAppContext, window: AnyWindowHandle) {
    act(cx, window, |window, _| window.activate_window());
    cx.run_until_parked();
}

fn resign_key(cx: &mut TestAppContext, window: AnyWindowHandle) {
    VisualTestContext::from_window(window, cx).deactivate_window();
    cx.run_until_parked();
}

fn pass(cx: &mut TestAppContext, time: Duration) {
    cx.executor().advance_clock(time);
    cx.run_until_parked();
}

fn click_row(cx: &mut TestAppContext, window: AnyWindowHandle, title: &str) {
    act(cx, window, |window, cx| {
        let row = listed_row(window, title);
        window.click(row, cx);
    });
    cx.run_until_parked();
}

fn start_with_unread(
    titles: &[&str],
    cx: &mut TestAppContext,
) -> (TestDaemon, AnyWindowHandle, Vec<SessionId>) {
    let daemon = TestDaemon::start();
    let ids = titles.iter().map(|title| file(&daemon, title)).collect();
    let window = start_app(daemon.home().clone(), cx);
    let mut expected: Vec<String> = titles.iter().map(|title| (*title).to_owned()).collect();
    expected.sort();
    wait_until(cx, window, "every session is listed unread", |window, _| {
        let mut unread = listed_unread_titles(window);
        unread.sort();
        unread == expected
    });
    (daemon, window, ids)
}

fn settle(cx: &mut TestAppContext, window: AnyWindowHandle) {
    for _ in 0..20 {
        cx.run_until_parked();
        act(cx, window, |window, cx| window.render_frame(cx));
        thread::sleep(UI_POLL);
    }
}

#[gpui_kit::test]
fn an_unread_session_open_for_two_seconds_in_the_key_window_becomes_read(cx: &mut TestAppContext) {
    let (daemon, window, ids) = start_with_unread(&["Spec"], cx);
    make_key(cx, window);
    click_row(cx, window, "Spec");

    pass(cx, JUST_UNDER_READ_AFTER);
    settle(cx, window);
    let unread_before = read_at_in_daemon(&daemon, &ids[0]);
    pass(cx, REST_OF_READ_AFTER);
    wait_until(cx, window, "the session is listed read", |window, _| {
        listed_read_titles(window) == ["Spec"]
    });

    assert_eq!(unread_before, None);
    assert!(read_at_in_daemon(&daemon, &ids[0]).is_some());
}

#[gpui_kit::test]
fn opening_another_session_first_cancels_the_countdown(cx: &mut TestAppContext) {
    let (daemon, window, ids) = start_with_unread(&["First", "Second"], cx);
    make_key(cx, window);
    click_row(cx, window, "First");
    pass(cx, JUST_UNDER_READ_AFTER);

    click_row(cx, window, "Second");
    pass(cx, JUST_UNDER_READ_AFTER);
    settle(cx, window);
    let second_too_soon = read_at_in_daemon(&daemon, &ids[1]);
    pass(cx, REST_OF_READ_AFTER);
    wait_until(
        cx,
        window,
        "the second session is listed read",
        |window, _| listed_read_titles(window) == ["Second"],
    );

    assert_eq!(second_too_soon, None);
    assert_eq!(read_at_in_daemon(&daemon, &ids[0]), None);
}

#[gpui_kit::test]
fn leaving_the_window_cancels_the_countdown_and_returning_starts_it_again(cx: &mut TestAppContext) {
    let (daemon, window, ids) = start_with_unread(&["Spec"], cx);
    make_key(cx, window);
    click_row(cx, window, "Spec");
    pass(cx, JUST_UNDER_READ_AFTER);

    resign_key(cx, window);
    pass(cx, READ_AFTER_AND_MORE);
    settle(cx, window);
    let while_away = read_at_in_daemon(&daemon, &ids[0]);
    make_key(cx, window);
    pass(cx, JUST_UNDER_READ_AFTER);
    settle(cx, window);
    let too_soon_after_return = read_at_in_daemon(&daemon, &ids[0]);
    pass(cx, REST_OF_READ_AFTER);
    wait_until(cx, window, "the session is listed read", |window, _| {
        listed_read_titles(window) == ["Spec"]
    });

    assert_eq!(while_away, None);
    assert_eq!(too_soon_after_return, None);
}

#[gpui_kit::test]
fn a_session_open_in_a_window_that_is_not_key_is_not_marked(cx: &mut TestAppContext) {
    let (daemon, window, ids) = start_with_unread(&["Spec"], cx);
    click_row(cx, window, "Spec");

    pass(cx, READ_AFTER_AND_MORE);
    settle(cx, window);

    assert_eq!(read_at_in_daemon(&daemon, &ids[0]), None);
    assert!(act(cx, window, |window, _| listed_unread_titles(window)
        == ["Spec"]));
}

#[gpui_kit::test]
fn a_session_marked_unread_while_open_stays_unread_until_opened_again(cx: &mut TestAppContext) {
    let (daemon, window, ids) = start_with_unread(&["First", "Second"], cx);
    make_key(cx, window);
    click_row(cx, window, "First");
    pass(cx, READ_AFTER_AND_MORE);
    wait_until(cx, window, "the session is listed read", |window, _| {
        listed_read_titles(window) == ["First"]
    });

    offered_by_menu_of(cx, window, "First");
    pick(cx, window, "Mark as Unread");
    wait_until(cx, window, "the session is listed unread", |window, _| {
        listed_read_titles(window).is_empty()
    });
    pass(cx, READ_AFTER_AND_MORE);
    settle(cx, window);
    let still_open = read_at_in_daemon(&daemon, &ids[0]);
    click_row(cx, window, "Second");
    click_row(cx, window, "First");
    pass(cx, READ_AFTER_AND_MORE);
    wait_until(
        cx,
        window,
        "the reopened session is listed read",
        |window, _| listed_read_titles(window).contains(&"First".to_owned()),
    );

    assert_eq!(still_open, None);
}

#[gpui_kit::test]
fn a_session_read_when_opened_is_not_marked_again_once_marked_unread_elsewhere(
    cx: &mut TestAppContext,
) {
    let (daemon, window, ids) = start_with_unread(&["Spec"], cx);
    client(&daemon).mark(ids[0].clone(), true).unwrap();
    wait_until(cx, window, "the session is listed read", |window, _| {
        listed_read_titles(window) == ["Spec"]
    });
    make_key(cx, window);
    click_row(cx, window, "Spec");

    client(&daemon).mark(ids[0].clone(), false).unwrap();
    wait_until(cx, window, "the session is listed unread", |window, _| {
        listed_unread_titles(window) == ["Spec"]
    });
    pass(cx, READ_AFTER_AND_MORE);
    settle(cx, window);

    assert_eq!(read_at_in_daemon(&daemon, &ids[0]), None);
}

#[gpui_kit::test]
fn marking_a_session_by_hand_before_two_seconds_pass_ends_its_countdown(cx: &mut TestAppContext) {
    let (daemon, window, ids) = start_with_unread(&["Spec"], cx);
    make_key(cx, window);
    click_row(cx, window, "Spec");

    offered_by_menu_of(cx, window, "Spec");
    pick(cx, window, "Mark as Read");
    wait_until(cx, window, "the session is listed read", |window, _| {
        listed_read_titles(window) == ["Spec"]
    });
    offered_by_menu_of(cx, window, "Spec");
    pick(cx, window, "Mark as Unread");
    wait_until(cx, window, "the session is listed unread", |window, _| {
        listed_unread_titles(window) == ["Spec"]
    });
    pass(cx, READ_AFTER_AND_MORE);
    settle(cx, window);

    assert_eq!(read_at_in_daemon(&daemon, &ids[0]), None);
}
