use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, App, AppContext, TestAppContext, Window};
use obelus_app::Config;
use obelus_app::test_support::{
    is_row_menu_open, listed_read_titles, listed_titles, listed_unread_titles, open_row_menu,
    pick_row_menu_item, row_menu_items,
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
