use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, App, AppContext, ElementId, Role, TestAppContext, Window};
use obelus_app::Config;
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::{annotate_session, review_session};
use obelus_protocol::{Home, Ruling, SessionId, Verdict};
use obelusd::test_support::TestDaemon;

const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

fn file(daemon: &TestDaemon, title: &str) -> SessionId {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(annotate_session(title, "/repos/alpha"))
        .unwrap()
}

fn start_app(home: Home, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.executor().allow_parking();
    let config = Config {
        home,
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

fn act(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    action: impl FnOnce(&mut Window, &mut App),
) {
    cx.update_window(window, |_, window, cx| action(window, cx))
        .unwrap();
}

fn choose_verdict(window: &mut Window, cx: &mut App, verdict: Verdict) {
    let label = match verdict {
        Verdict::Approved => return window.click("approve", cx),
        Verdict::ChangesRequested => "Request changes",
        Verdict::Dismissed => "Dismiss",
    };
    window.within("verdicts").click("popup", cx);
    let mut menu = window.within("popup-menu");
    let item = menu.find_by_label(label).path().last().cloned().unwrap();
    menu.click(item, cx);
}

fn shown(window: &Window, id: &'static str) -> bool {
    window.try_find(id).is_some_and(|element| element.visible())
}

fn listed_titles(window: &Window) -> Vec<String> {
    window
        .find_all_by_role(Role::ListItem)
        .into_iter()
        .map(|row| row.label().unwrap().to_owned())
        .collect()
}

fn open(cx: &mut TestAppContext, window: AnyWindowHandle, id: &SessionId) {
    act(cx, window, |window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    });
    wait_until(cx, window, "the decision actions are shown", |window, _| {
        shown(window, "decision-actions")
    });
}

fn comment(cx: &mut TestAppContext, window: AnyWindowHandle, text: &str) {
    act(cx, window, |window, cx| {
        window.click("comment-toggle", cx);
        window.click("decision-comment", cx);
        window.input(text, cx);
    });
}

fn label_of(window: &Window, id: &'static str) -> String {
    window.find(id).label().unwrap().to_owned()
}

fn decision_of(daemon: &TestDaemon, id: &SessionId) -> Option<Ruling> {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .decision(id.clone())
        .unwrap()
        .map(|decision| decision.ruling)
}

#[gpui_kit::test]
fn approving_sends_the_overall_comment_and_moves_on_to_the_next_pending_session(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let staying = file(&daemon, "Staying");
    let approved = file(&daemon, "Approved");
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "both sessions are listed", |window, _| {
        listed_titles(window).len() == 2
    });
    open(cx, window, &approved);

    comment(cx, window, "Ship it");
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::Approved)
    });

    wait_until(
        cx,
        window,
        "only the staying session is listed, open and decidable",
        |window, _| listed_titles(window) == ["Staying"] && shown(window, "decision-actions"),
    );
    assert_eq!(
        decision_of(&daemon, &approved),
        Some(Ruling {
            verdict: Verdict::Approved,
            comment: Some("Ship it".to_owned()),
            annotations: Vec::new(),
        })
    );
    assert_eq!(decision_of(&daemon, &staying), None);
}

#[gpui_kit::test]
fn the_comment_starts_empty_for_the_next_session_and_a_blank_comment_is_left_out(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let second = file(&daemon, "Second");
    let first = file(&daemon, "First");
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "both sessions are listed", |window, _| {
        listed_titles(window).len() == 2
    });
    open(cx, window, &first);
    comment(cx, window, "Not this");
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::Dismissed)
    });
    wait_until(
        cx,
        window,
        "the second session is decidable",
        |window, _| listed_titles(window) == ["Second"] && shown(window, "decision-actions"),
    );

    comment(cx, window, "   ");
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });

    wait_until(cx, window, "nothing is waiting", |window, _| {
        shown(window, "empty-queue") && !shown(window, "decision-actions")
    });
    assert_eq!(
        decision_of(&daemon, &first).map(|ruling| ruling.verdict),
        Some(Verdict::Dismissed)
    );
    assert_eq!(
        decision_of(&daemon, &second),
        Some(Ruling {
            verdict: Verdict::ChangesRequested,
            comment: None,
            annotations: Vec::new(),
        })
    );
}

#[gpui_kit::test]
fn a_decision_the_daemon_never_records_is_reported_and_can_be_sent_again(cx: &mut TestAppContext) {
    let mut daemon = TestDaemon::start();
    let id = file(&daemon, "Spec");
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window) == ["Spec"]
    });
    open(cx, window, &id);
    daemon.stop();

    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::Approved)
    });

    wait_until(
        cx,
        window,
        "the decision is reported as not recorded",
        |window, _| shown(window, "decision-not-recorded") && shown(window, "decision-actions"),
    );
    daemon.restart();
    assert_eq!(decision_of(&daemon, &id), None);

    wait_until(cx, window, "the app reconnects", |window, _| {
        !shown(window, "disconnected")
    });
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::Approved)
    });

    wait_until(cx, window, "the session is decided", |window, _| {
        shown(window, "empty-queue")
    });
    assert_eq!(
        decision_of(&daemon, &id),
        Some(Ruling {
            verdict: Verdict::Approved,
            comment: None,
            annotations: Vec::new(),
        })
    );
}

#[gpui_kit::test]
fn a_comment_stays_with_its_session_while_another_is_open(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let other = file(&daemon, "Other");
    let commented = file(&daemon, "Commented");
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "both sessions are listed", |window, _| {
        listed_titles(window).len() == 2
    });
    open(cx, window, &commented);
    comment(cx, window, "Kept");
    open(cx, window, &other);
    comment(cx, window, "Elsewhere");

    open(cx, window, &commented);
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::ChangesRequested)
    });

    wait_until(
        cx,
        window,
        "the commented session is decided",
        |window, _| listed_titles(window) == ["Other"],
    );
    assert_eq!(
        decision_of(&daemon, &commented).and_then(|ruling| ruling.comment),
        Some("Kept".to_owned())
    );
}

#[gpui_kit::test]
fn the_header_names_the_open_session_its_group_and_kind(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(review_session("Socket errors", "/repos/beta"))
        .unwrap();
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window) == ["Socket errors"]
    });

    open(cx, window, &id);

    act(cx, window, |window, _| {
        assert_eq!(label_of(window, "session-title"), "Socket errors");
        assert_eq!(label_of(window, "session-group"), "/repos/beta");
        assert_eq!(label_of(window, "session-kind"), "Review");
        assert!(shown(window, "unified-diff") && shown(window, "split-diff"));
    });
}

#[gpui_kit::test]
fn the_overall_comment_is_hidden_until_revealed_and_survives_being_hidden(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = file(&daemon, "Spec");
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window) == ["Spec"]
    });
    open(cx, window, &id);
    act(cx, window, |window, _| {
        assert!(!shown(window, "decision-comment"));
        assert!(window.try_find_by_label("Comment").is_some());
        assert_eq!(window.find("comment-toggle").checked(), Some(false));
    });

    comment(cx, window, "Ship it once the docs land");
    act(cx, window, |window, _| {
        assert_eq!(window.find("comment-toggle").checked(), Some(true));
    });
    act(cx, window, |window, cx| window.click("comment-toggle", cx));
    act(cx, window, |window, _| {
        assert!(!shown(window, "decision-comment"));
        assert!(window.try_find_by_label("Comment (written)").is_some());
    });
    act(cx, window, |window, cx| window.click("comment-toggle", cx));
    act(cx, window, |window, _| {
        assert_eq!(
            window.find_by_label("Overall comment").value(),
            Some("Ship it once the docs land")
        );
    });
    act(cx, window, |window, cx| window.click("comment-toggle", cx));

    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::Approved)
    });

    wait_until(cx, window, "the session is decided", |window, _| {
        shown(window, "empty-queue")
    });
    assert_eq!(
        decision_of(&daemon, &id),
        Some(Ruling {
            verdict: Verdict::Approved,
            comment: Some("Ship it once the docs land".to_owned()),
            annotations: Vec::new(),
        })
    );
}
