use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, App, AppContext, Role, TestAppContext, Window};
use obelus_client::Client;
use obelus_protocol::{Filing, NewSession, Subject, Title};
use obelusd::test_support::TestDaemon;

const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

fn file(daemon: &TestDaemon, group: &str, title: &str) {
    Client::connect(&daemon.home().socket())
        .unwrap()
        .create(NewSession {
            filing: Filing {
                title: Title::try_from(title.to_owned()).unwrap(),
                group: PathBuf::from(group),
                subject: Subject::Annotate {
                    path: PathBuf::from(group).join("doc.md"),
                },
            },
            snapshot: "# Doc\n".to_owned(),
        })
        .unwrap();
}

fn start_app(socket: &Path, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.executor().allow_parking();
    let socket = socket.to_path_buf();
    cx.update(|cx| obelus_app::start(socket, RECONNECT_INTERVAL, cx))
        .unwrap()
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

fn shown(window: &Window, id: &'static str) -> bool {
    window.try_find(id).is_some_and(|element| element.visible())
}

fn sidebar(window: &Window) -> Vec<(String, Vec<String>)> {
    let rows = window.find_all_by_role(Role::ListItem);
    window
        .find_all_by_role(Role::List)
        .into_iter()
        .map(|group| {
            let titles = rows
                .iter()
                .filter(|row| row.path().starts_with(group.path()))
                .map(|row| row.label().unwrap().to_owned())
                .collect();
            (group.label().unwrap().to_owned(), titles)
        })
        .collect()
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

    let window = start_app(&daemon.home().socket(), cx);

    wait_until(cx, window, "the filed sessions are listed", |window, _| {
        sidebar(window)
            == [
                group("/repos/alpha", &["Alpha second", "Alpha first"]),
                group("/repos/beta", &["Beta first"]),
            ]
    });

    file(&daemon, "/repos/beta", "Beta second");

    wait_until(cx, window, "the new session is listed", |window, _| {
        sidebar(window)
            == [
                group("/repos/beta", &["Beta second", "Beta first"]),
                group("/repos/alpha", &["Alpha second", "Alpha first"]),
            ]
    });
}

#[gpui_kit::test]
fn an_empty_queue_says_nothing_is_waiting(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();

    let window = start_app(&daemon.home().socket(), cx);

    wait_until(cx, window, "the empty queue is shown", |window, _| {
        shown(window, "empty-queue")
    });
}

#[gpui_kit::test]
fn shows_a_disconnected_state_while_the_daemon_is_down_and_recovers(cx: &mut TestAppContext) {
    let mut daemon = TestDaemon::start();
    let window = start_app(&daemon.home().socket(), cx);
    wait_until(cx, window, "the app is connected", |window, _| {
        shown(window, "empty-queue")
    });

    daemon.stop();

    wait_until(
        cx,
        window,
        "the disconnected state is shown",
        |window, _| shown(window, "disconnected") && !shown(window, "empty-queue"),
    );

    daemon.restart();
    file(&daemon, "/repos/alpha", "After restart");

    wait_until(cx, window, "the app reconnects", |window, _| {
        !shown(window, "disconnected")
            && sidebar(window) == [group("/repos/alpha", &["After restart"])]
    });
}

#[gpui_kit::test]
fn never_starts_a_daemon_of_its_own(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let socket = home.path().join("obelusd.sock");

    let window = start_app(&socket, cx);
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
    let window = start_app(&daemon.home().socket(), cx);
    wait_until(cx, window, "the app is connected", |window, _| {
        shown(window, "empty-queue")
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
    let reopened = cx.update(obelus_app::show_queue_window).unwrap();
    wait_until(
        cx,
        reopened,
        "the reopened window lists the session",
        |window, _| sidebar(window) == [group("/repos/alpha", &["Filed while closed"])],
    );
}

#[gpui_kit::test]
fn showing_the_queue_window_while_it_is_open_reuses_it(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let window = start_app(&daemon.home().socket(), cx);

    let shown_again = cx.update(obelus_app::show_queue_window).unwrap();

    assert_eq!(shown_again, window);
    assert_eq!(cx.windows(), [window]);
}

#[gpui_kit::test]
fn showing_the_queue_window_before_the_app_starts_is_an_error(cx: &mut TestAppContext) {
    let shown = cx.update(obelus_app::show_queue_window);

    assert!(shown.is_err());
    assert!(cx.windows().is_empty());
}
