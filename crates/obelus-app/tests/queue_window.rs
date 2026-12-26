use std::cell::Cell;
use std::os::unix::net::UnixListener;
use std::rc::Rc;
use std::thread;

use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, AppContext, ElementId, Pixels, TestAppContext, Window, point, px, size,
};
use obelus_app::test_support::{
    RECONNECT_INTERVAL, listed_pending_groups, listed_row, listed_titles, open_session_title,
    open_url_of, sidebar_statuses, start_app, start_app_for_user, wait_until,
};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::annotate_session;
use obelus_protocol::{Home, SessionId, SessionUrl};
use obelusd::test_support::TestDaemon;

fn file(daemon: &TestDaemon, group: &str, title: &str) -> SessionId {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(annotate_session(title, group))
        .unwrap()
}

fn show_queue_window(cx: &mut TestAppContext) -> anyhow::Result<AnyWindowHandle> {
    let showing = cx.update(obelus_app::show_queue_window);
    cx.foreground_executor().block_test(showing)
}

fn shown(window: &Window, id: &'static str) -> bool {
    window.try_find(id).is_some_and(|element| element.visible())
}

fn pending_header_label(window: &Window) -> Option<String> {
    window
        .try_find("pending-header")
        .filter(|header| header.visible())
        .and_then(|header| header.label().map(str::to_owned))
}

fn group(path: &str, titles: &[&str]) -> (String, Vec<String>) {
    (
        path.to_owned(),
        titles.iter().map(|title| (*title).to_owned()).collect(),
    )
}

#[gpui_kit::test]
fn lists_pending_sessions_by_group_newest_first_and_adds_new_ones_live(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    file(&daemon, "/repos/alpha", "Alpha first");
    file(&daemon, "/repos/beta", "Beta first");
    file(&daemon, "/repos/alpha", "Alpha second");

    let window = start_app(daemon.home(), cx);

    wait_until(cx, window, "the filed sessions are listed", |window, _| {
        listed_pending_groups(window)
            == [
                group("/repos/alpha", &["Alpha second", "Alpha first"]),
                group("/repos/beta", &["Beta first"]),
            ]
    });

    file(&daemon, "/repos/beta", "Beta second");

    wait_until(cx, window, "the new session is listed", |window, _| {
        listed_pending_groups(window)
            == [
                group("/repos/beta", &["Beta second", "Beta first"]),
                group("/repos/alpha", &["Alpha second", "Alpha first"]),
            ]
    });
}

#[gpui_kit::test]
fn a_group_under_the_user_home_is_labelled_from_the_tilde(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    file(&daemon, "/Users/jo/repos/alpha", "Plan");

    let window = start_app_for_user(daemon.home(), Some("/Users/jo".into()), cx);

    wait_until(cx, window, "the group is listed", |window, _| {
        listed_pending_groups(window) == [group("~/repos/alpha", &["Plan"])]
    });
}

fn open_session(cx: &mut TestAppContext, window: AnyWindowHandle, title: &str) {
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window).iter().any(|listed| listed == title)
    });
    cx.update_window(window, |_, window, cx| {
        let row = listed_row(window, title);
        window.click(row, cx);
    })
    .unwrap();
    wait_until(cx, window, "the session is open", |window, _| {
        shown(window, "session-title")
    });
}

#[gpui_kit::test]
fn the_sidebar_toggle_hides_the_sidebar_and_brings_it_back(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    file(&daemon, "/repos/alpha", "Plan");
    let window = start_app(daemon.home().clone(), cx);
    open_session(cx, window, "Plan");

    cx.update_window(window, |_, window, cx| window.click("sidebar-toggle", cx))
        .unwrap();
    wait_until(
        cx,
        window,
        "the open session takes the full width",
        |window, _| {
            listed_pending_groups(window).is_empty()
                && content_left(window) == px(0.)
                && shown(window, "session-title")
                && window.try_find_by_label("Show sidebar").is_some()
        },
    );

    cx.update_window(window, |_, window, cx| window.click("sidebar-toggle", cx))
        .unwrap();
    wait_until(cx, window, "the sidebar is back", |window, _| {
        listed_pending_groups(window) == vec![group("/repos/alpha", &["Plan"])]
            && content_left(window) > px(0.)
            && window.try_find_by_label("Hide sidebar").is_some()
    });
}

fn content_left(window: &Window) -> Pixels {
    window.find("content").bounds().left()
}

fn drag_sidebar_edge_to(cx: &mut TestAppContext, window: AnyWindowHandle, x: Pixels) {
    cx.update_window(window, |_, window, cx| {
        let content = window.find("content").bounds();
        let y = content.center().y;
        window.drag(point(content.left() - px(2.), y), point(x, y), cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn dragging_the_sidebar_edge_resizes_it_for_every_session(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    file(&daemon, "/repos/alpha", "Plan");
    file(&daemon, "/repos/alpha", "Spec");
    let window = start_app(daemon.home().clone(), cx);
    open_session(cx, window, "Plan");

    drag_sidebar_edge_to(cx, window, px(400.));
    wait_until(cx, window, "the sidebar is 400px wide", |window, _| {
        content_left(window) == px(400.)
    });

    open_session(cx, window, "Spec");
    wait_until(
        cx,
        window,
        "the next session keeps the dragged width",
        |window, _| content_left(window) == px(400.),
    );
}

#[gpui_kit::test]
fn the_sidebar_width_stays_within_its_bounds(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    file(&daemon, "/repos/alpha", "Plan");
    let window = start_app(daemon.home().clone(), cx);
    open_session(cx, window, "Plan");

    drag_sidebar_edge_to(cx, window, px(40.));
    wait_until(
        cx,
        window,
        "the sidebar is at its narrowest",
        |window, _| content_left(window) == px(200.),
    );

    drag_sidebar_edge_to(cx, window, px(900.));
    wait_until(cx, window, "the sidebar is at its widest", |window, _| {
        content_left(window) == px(560.)
    });
}

#[gpui_kit::test]
fn a_narrowed_window_shrinks_a_wide_sidebar_before_the_open_session(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    file(&daemon, "/repos/alpha", "Plan");
    let window = start_app(daemon.home().clone(), cx);
    open_session(cx, window, "Plan");
    drag_sidebar_edge_to(cx, window, px(560.));
    wait_until(cx, window, "the sidebar is at its widest", |window, _| {
        content_left(window) == px(560.)
    });

    cx.simulate_window_resize(window, size(px(700.), px(640.)));
    wait_until(
        cx,
        window,
        "the sidebar gives way to the open session",
        |window, _| content_left(window) == px(340.),
    );
}

#[gpui_kit::test]
fn the_sidebar_cannot_be_hidden_while_no_session_is_open(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    file(&daemon, "/repos/alpha", "Plan");
    let window = start_app(daemon.home().clone(), cx);

    wait_until(
        cx,
        window,
        "the queue is listed without a sidebar toggle",
        |window, _| {
            listed_pending_groups(window) == vec![group("/repos/alpha", &["Plan"])]
                && window.try_find("sidebar-toggle").is_none()
        },
    );
}

#[gpui_kit::test]
fn an_empty_queue_says_nothing_is_waiting_only_in_the_main_pane(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();

    let window = start_app(daemon.home(), cx);

    wait_until(
        cx,
        window,
        "nothing to review is shown and the sidebar says nothing",
        |window, _| shown(window, "nothing-to-review") && sidebar_statuses(window).is_empty(),
    );
}

#[gpui_kit::test]
fn nothing_pending_shows_nothing_to_review_until_a_session_is_filed(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "nothing to review is shown", |window, _| {
        shown(window, "nothing-to-review") && !shown(window, "no-open-session")
    });

    file(&daemon, "/repos/alpha", "Plan");

    wait_until(
        cx,
        window,
        "the filed session waits to be selected",
        |window, _| shown(window, "no-open-session") && !shown(window, "nothing-to-review"),
    );
}

#[gpui_kit::test]
fn the_pending_header_counts_the_sessions_waiting_even_when_there_are_none(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the header counts no sessions", |window, _| {
        pending_header_label(window).as_deref() == Some("0 pending")
    });

    file(&daemon, "/repos/alpha", "Plan");
    file(&daemon, "/repos/beta", "Spec");

    wait_until(cx, window, "the header counts both", |window, _| {
        pending_header_label(window).as_deref() == Some("2 pending")
    });
}

#[gpui_kit::test]
fn shows_a_disconnected_state_while_the_daemon_is_down_and_recovers(cx: &mut TestAppContext) {
    let mut daemon = TestDaemon::start();
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the app is connected", |window, _| {
        shown(window, "nothing-to-review")
    });

    daemon.stop();

    wait_until(
        cx,
        window,
        "the disconnected state is shown",
        |window, _| {
            shown(window, "disconnected")
                && !shown(window, "nothing-to-review")
                && pending_header_label(window).is_none()
        },
    );

    daemon.restart();
    file(&daemon, "/repos/alpha", "After restart");

    wait_until(cx, window, "the app reconnects", |window, _| {
        !shown(window, "disconnected")
            && listed_pending_groups(window) == [group("/repos/alpha", &["After restart"])]
    });
}

fn shown_inside(window: &Window, id: &'static str, container: &'static str) -> bool {
    let container = ElementId::from(container);
    window
        .try_find(id)
        .is_some_and(|element| element.visible() && element.path().contains(&container))
}

fn says_why_obelusd_is_unreachable(window: &Window) -> bool {
    window
        .try_find("disconnected")
        .and_then(|status| status.label().map(str::to_owned))
        .and_then(|label| {
            label
                .strip_prefix("obelusd is not reachable. Retrying… ")
                .map(|reason| !reason.is_empty())
        })
        .unwrap_or(false)
}

fn asks_for_no_session(window: &Window) -> bool {
    !shown(window, "no-open-session") && !shown(window, "nothing-to-review")
}

#[gpui_kit::test]
fn the_main_pane_says_it_is_connecting_while_no_session_is_open(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let home = Home::new(root.path());
    let _silent_obelusd = UnixListener::bind(home.socket()).unwrap();

    let window = start_app(home, cx);

    wait_until(
        cx,
        window,
        "only the main pane says it is connecting",
        |window, _| {
            shown_inside(window, "connecting", "content")
                && !shown_inside(window, "connecting", "sidebar")
                && asks_for_no_session(window)
        },
    );
}

#[gpui_kit::test]
fn the_main_pane_says_obelusd_is_unreachable_while_no_session_is_open(cx: &mut TestAppContext) {
    let mut daemon = TestDaemon::start();
    file(&daemon, "/repos/alpha", "Plan");
    let window = start_app(daemon.home(), cx);
    wait_until(
        cx,
        window,
        "the session waits to be selected",
        |window, _| shown(window, "no-open-session"),
    );

    daemon.stop();

    wait_until(
        cx,
        window,
        "only the main pane says obelusd is unreachable",
        |window, _| {
            shown_inside(window, "disconnected", "content")
                && !shown_inside(window, "disconnected", "sidebar")
                && says_why_obelusd_is_unreachable(window)
                && asks_for_no_session(window)
        },
    );
}

#[gpui_kit::test]
fn the_sidebar_says_obelusd_is_unreachable_while_a_session_is_open(cx: &mut TestAppContext) {
    let mut daemon = TestDaemon::start();
    file(&daemon, "/repos/alpha", "Plan");
    let window = start_app(daemon.home(), cx);
    open_session(cx, window, "Plan");

    daemon.stop();

    wait_until(
        cx,
        window,
        "only the sidebar says obelusd is unreachable",
        |window, _| {
            shown_inside(window, "disconnected", "sidebar")
                && !shown_inside(window, "disconnected", "content")
        },
    );
}

#[gpui_kit::test]
fn never_starts_a_daemon_of_its_own(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let home = Home::new(root.path());
    let socket = home.socket();

    let window = start_app(home, cx);
    wait_until(
        cx,
        window,
        "the disconnected state is shown",
        |window, _| shown(window, "disconnected"),
    );
    thread::sleep(RECONNECT_INTERVAL * 5);
    cx.run_until_parked();

    assert!(!socket.exists());
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(shown(window, "disconnected"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn closing_the_window_keeps_the_app_and_its_queue_running(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the app is connected", |window, _| {
        shown(window, "nothing-to-review")
    });
    let quit_requested = Rc::new(Cell::new(false));
    let _quit_observer = cx.update(|cx| {
        let quit_requested = Rc::clone(&quit_requested);
        cx.on_app_quit(move |_| {
            quit_requested.set(true);
            async {}
        })
    });

    cx.update_window(window, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    file(&daemon, "/repos/alpha", "Filed while closed");

    assert!(cx.windows().is_empty());
    assert!(!quit_requested.get());
    let reopened = show_queue_window(cx).unwrap();
    wait_until(
        cx,
        reopened,
        "the reopened window lists the session",
        |window, _| {
            listed_pending_groups(window) == [group("/repos/alpha", &["Filed while closed"])]
        },
    );
}

#[gpui_kit::test]
fn showing_the_queue_window_while_it_is_open_reuses_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = start_app(daemon.home(), cx);

    let shown_again = show_queue_window(cx).unwrap();

    assert_eq!(shown_again, window);
    assert_eq!(cx.windows(), [window]);
}

#[gpui_kit::test]
fn showing_the_queue_window_while_it_is_opening_waits_for_that_window(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = start_app(daemon.home(), cx);
    cx.update_window(window, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();

    let (first, second) = cx.update(|cx| {
        (
            obelus_app::show_queue_window(cx),
            obelus_app::show_queue_window(cx),
        )
    });
    let first = cx.foreground_executor().block_test(first).unwrap();
    let second = cx.foreground_executor().block_test(second).unwrap();

    assert_eq!(first, second);
    assert_eq!(cx.windows(), [first]);
}

#[gpui_kit::test]
fn a_window_closed_before_it_finished_opening_is_opened_afresh_next_time(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = start_app(daemon.home(), cx);
    cx.update_window(window, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();

    let showing = cx.update(obelus_app::show_queue_window);
    while cx.windows().is_empty() {
        assert!(cx.executor().tick(), "the window was never created");
    }
    let [half_open] = cx.windows()[..] else {
        panic!("expected one window, got {:?}", cx.windows());
    };
    cx.update_window(half_open, |_, window, _| window.remove_window())
        .unwrap();
    let closed_while_opening = cx.foreground_executor().block_test(showing);
    let shown_again = show_queue_window(cx).unwrap();

    assert!(closed_while_opening.is_err());
    assert_eq!(cx.windows(), [shown_again]);
}

#[gpui_kit::test]
fn a_session_url_while_the_window_is_opening_opens_that_session_in_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = start_app(daemon.home(), cx);
    cx.update_window(window, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    let filed = file(&daemon, "/repos/alpha", "Filed while closed");
    let url = SessionUrl::from(filed).to_string();

    let (showing, opening_url) = cx.update(|cx| {
        (
            obelus_app::show_queue_window(cx),
            obelus_app::open_session_url(&url, cx).unwrap(),
        )
    });
    let shown = cx.foreground_executor().block_test(showing).unwrap();
    cx.foreground_executor().block_test(opening_url).unwrap();

    assert_eq!(cx.windows(), [shown]);
    wait_until(cx, shown, "the url's session is open", |window, _| {
        open_session_title(window).as_deref() == Some("Filed while closed")
    });
}

#[gpui_kit::test]
fn showing_the_queue_window_before_the_app_starts_is_an_error(cx: &mut TestAppContext) {
    let shown = show_queue_window(cx);

    assert!(shown.is_err());
    assert!(cx.windows().is_empty());
}

#[gpui_kit::test]
fn a_session_url_opens_that_session(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let spec = file(&daemon, "/repos/alpha", "Spec");
    file(&daemon, "/repos/alpha", "Plan");
    let window = start_app(daemon.home(), cx);

    open_url_of(cx, spec);

    wait_until(cx, window, "the url's session is open", |window, _| {
        open_session_title(window).as_deref() == Some("Spec")
    });
    assert_eq!(cx.windows(), [window]);
}

#[gpui_kit::test]
fn a_session_url_reopens_a_closed_window_on_that_session(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the app is connected", |window, _| {
        shown(window, "nothing-to-review")
    });
    cx.update_window(window, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    let filed = file(&daemon, "/repos/alpha", "Filed while closed");

    open_url_of(cx, filed);

    let [reopened] = cx.windows()[..] else {
        panic!("expected one reopened window, got {:?}", cx.windows());
    };
    wait_until(cx, reopened, "the url's session is open", |window, _| {
        open_session_title(window).as_deref() == Some("Filed while closed")
    });
}

#[gpui_kit::test]
fn a_url_that_names_no_session_is_refused_without_showing_a_window(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = start_app(daemon.home(), cx);
    cx.update_window(window, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();

    let opened = cx.update(|cx| obelus_app::open_session_url("obelus://settings", cx));

    assert!(opened.is_err());
    assert!(cx.windows().is_empty());
}
