use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::component::ThemeMode;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, App, AppContext, ElementId, TestAppContext, Window};
use obelus_app::test_support::{
    choose_verdict, decide_with_staged_verdict, is_verdict_staged, listed_titles, stage_verdict,
};
use obelus_app::{Appearance, Config};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::{
    MARKDOWN_SNAPSHOT, annotate_decision, annotate_filing, annotate_session, decided,
    review_session, summary,
};
use obelus_protocol::{
    ErrorCode, Event, Home, Request, Response, Ruling, Session, SessionId, SessionSummary, Verdict,
};
use obelusd::test_support::{ScriptedConnection, ScriptedDaemon, TestDaemon};

const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);
const SETTLE: Duration = Duration::from_millis(200);

struct DecideHoldingDaemon {
    scripted: ScriptedDaemon,
    subscribers: Receiver<ScriptedConnection>,
    decides: Receiver<ScriptedConnection>,
}

struct HeldDecide {
    connection: ScriptedConnection,
}

impl DecideHoldingDaemon {
    fn serve(sessions: Vec<SessionSummary>) -> Self {
        let (subscribed, subscribers) = mpsc::channel();
        let (decided, decides) = mpsc::channel();
        let scripted = ScriptedDaemon::serve(move |connection| {
            answer(connection, &sessions, &subscribed, &decided);
        });
        Self {
            scripted,
            subscribers,
            decides,
        }
    }

    fn home(&self) -> Home {
        self.scripted.home()
    }

    fn announce(&self, event: &Event) -> ScriptedConnection {
        let mut subscriber = self.subscribers.recv_timeout(UI_DEADLINE).unwrap();
        subscriber.send(event);
        subscriber
    }

    fn finish(self) {
        self.scripted.finish();
    }

    fn held_decide(&self) -> HeldDecide {
        HeldDecide {
            connection: self.decides.recv_timeout(UI_DEADLINE).unwrap(),
        }
    }
}

impl HeldDecide {
    fn reply_and_wait_for_close(mut self, response: &Response) {
        self.connection.reply(response);
        self.connection.wait_for_the_client_to_leave();
    }
}

fn answer(
    mut connection: ScriptedConnection,
    sessions: &[SessionSummary],
    subscribed: &Sender<ScriptedConnection>,
    decided: &Sender<ScriptedConnection>,
) {
    connection.greet();
    match connection.next_request() {
        Request::Subscribe => {
            connection.reply(&Response::Subscribed {
                sessions: sessions.to_vec(),
            });
            let _ = subscribed.send(connection);
        }
        Request::Get { id } => {
            let summary = sessions
                .iter()
                .find(|session| session.metadata.id == id)
                .unwrap()
                .clone();
            let session = Session {
                summary,
                snapshot: MARKDOWN_SNAPSHOT.to_owned(),
                description: None,
                attachments: Vec::new(),
            };
            connection.reply(&Response::Session { session });
        }
        Request::Decide { .. } => {
            let _ = decided.send(connection);
        }
        request => panic!("the decide-holding daemon does not answer {request:?}"),
    }
}

fn file(daemon: &TestDaemon, title: &str) -> SessionId {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(annotate_session(title, "/repos/alpha"))
        .unwrap()
}

fn start_app(home: Home, cx: &mut TestAppContext) -> AnyWindowHandle {
    start_app_for_user(home, None, cx)
}

fn start_app_for_user(
    home: Home,
    user_home: Option<PathBuf>,
    cx: &mut TestAppContext,
) -> AnyWindowHandle {
    cx.executor().allow_parking();
    let config = Config {
        home,
        user_home,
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

fn act(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    action: impl FnOnce(&mut Window, &mut App),
) {
    cx.update_window(window, |_, window, cx| action(window, cx))
        .unwrap();
}

fn shown(window: &Window, id: &'static str) -> bool {
    window.try_find(id).is_some_and(|element| element.visible())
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
fn a_verdict_picked_from_the_menu_is_staged_on_the_button_and_sent_only_when_pressed(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let id = file(&daemon, "Spec");
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window) == ["Spec"]
    });
    open(cx, window, &id);
    act(cx, window, |window, _| {
        assert!(is_verdict_staged(window, Verdict::Approved));
    });

    act(cx, window, |window, cx| {
        stage_verdict(window, cx, Verdict::ChangesRequested)
    });

    wait_until(
        cx,
        window,
        "the button offers to request changes",
        |window, _| is_verdict_staged(window, Verdict::ChangesRequested),
    );
    let settled_at = Instant::now() + SETTLE;
    while Instant::now() < settled_at {
        cx.run_until_parked();
        thread::sleep(UI_POLL);
    }
    assert_eq!(decision_of(&daemon, &id), None);
    act(cx, window, |window, _| {
        assert_eq!(listed_titles(window), ["Spec"]);
    });

    act(cx, window, decide_with_staged_verdict);

    wait_until(cx, window, "the session is decided", |window, _| {
        shown(window, "empty-queue")
    });
    assert_eq!(
        decision_of(&daemon, &id).map(|ruling| ruling.verdict),
        Some(Verdict::ChangesRequested)
    );
}

#[gpui_kit::test]
fn every_session_starts_with_approve_staged_and_keeps_its_own_staged_verdict(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let other = file(&daemon, "Other");
    let staged = file(&daemon, "Staged");
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "both sessions are listed", |window, _| {
        listed_titles(window).len() == 2
    });
    open(cx, window, &staged);
    act(cx, window, |window, cx| {
        stage_verdict(window, cx, Verdict::Dismissed)
    });
    wait_until(cx, window, "the button offers to dismiss", |window, _| {
        is_verdict_staged(window, Verdict::Dismissed)
    });

    open(cx, window, &other);
    act(cx, window, |window, _| {
        assert!(is_verdict_staged(window, Verdict::Approved));
    });

    open(cx, window, &staged);
    act(cx, window, |window, _| {
        assert!(is_verdict_staged(window, Verdict::Dismissed));
    });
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
fn the_header_shows_a_group_under_the_user_home_from_the_tilde(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let id = Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket()))
        .unwrap()
        .create(review_session("Socket errors", "/Users/jo/repos/beta"))
        .unwrap();
    let window = start_app_for_user(daemon.home(), Some("/Users/jo".into()), cx);
    wait_until(cx, window, "the session is listed", |window, _| {
        listed_titles(window) == ["Socket errors"]
    });

    open(cx, window, &id);

    act(cx, window, |window, _| {
        assert_eq!(label_of(window, "session-group"), "~/repos/beta");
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

#[gpui_kit::test]
fn a_decide_reply_that_lands_after_the_decided_event_leaves_the_next_session_alone(
    cx: &mut TestAppContext,
) {
    let leaving = summary(
        "ob-aaaaa1",
        "2026-11-29T10:00:00Z",
        annotate_filing("Leaving", "/repos/alpha"),
    );
    let staying = summary(
        "ob-bbbbb1",
        "2026-11-29T09:00:00Z",
        annotate_filing("Staying", "/repos/alpha"),
    );
    let daemon = DecideHoldingDaemon::serve(vec![leaving.clone(), staying]);
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "both sessions are listed", |window, _| {
        listed_titles(window).len() == 2
    });
    open(cx, window, &leaving.metadata.id);
    act(cx, window, |window, cx| {
        choose_verdict(window, cx, Verdict::Approved)
    });
    let held = daemon.held_decide();

    let _subscriber = daemon.announce(&Event::Decided {
        session: decided(leaving, annotate_decision("2026-11-29T12:00:00Z")),
    });
    wait_until(
        cx,
        window,
        "the staying session is open and decidable",
        |window, _| listed_titles(window) == ["Staying"] && shown(window, "decision-actions"),
    );
    held.reply_and_wait_for_close(&Response::Error {
        code: ErrorCode::Storage,
        message: "the disk is full".to_owned(),
    });

    let settled_at = Instant::now() + SETTLE;
    while Instant::now() < settled_at {
        cx.run_until_parked();
        act(cx, window, |window, cx| {
            window.render_frame(cx);
            assert!(!shown(window, "decision-not-recorded"));
            assert!(shown(window, "decision-actions"));
        });
        thread::sleep(UI_POLL);
    }
    daemon.finish();
}
