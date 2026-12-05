use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::Arc;

use obelus_protocol::test_support::{
    annotate_decision, annotate_session, review_decision, review_session, session_id,
};
use obelus_protocol::{
    DaemonHello, ErrorCode, Event, Home, MAX_REQUEST_BYTES, NewSession, PROTOCOL_VERSION, Request,
    Response, Ruling, SessionId, Verdict, VersionMismatch,
};
use obelusd::test_support::TestDaemon;
use obelusd::{Config, Daemon, SilentNotifier, StartError, SystemClock};
use serde::de::DeserializeOwned;
use tokio::runtime::Runtime;

const REPLY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

fn connect(daemon: &TestDaemon) -> RawConnection {
    let stream = UnixStream::connect(daemon.home().socket()).unwrap();
    stream.set_read_timeout(Some(REPLY_TIMEOUT)).unwrap();
    RawConnection {
        reader: BufReader::new(stream.try_clone().unwrap()),
        writer: stream,
    }
}

struct RawConnection {
    reader: BufReader<UnixStream>,
    writer: UnixStream,
}

impl RawConnection {
    fn exchange<T: DeserializeOwned>(&mut self, line: &str) -> T {
        self.exchange_bytes(format!("{line}\n").as_bytes())
    }

    fn exchange_bytes<T: DeserializeOwned>(&mut self, bytes: &[u8]) -> T {
        self.writer.write_all(bytes).unwrap();
        let mut reply = String::new();
        self.reader.read_line(&mut reply).unwrap();
        serde_json::from_str(&reply).unwrap()
    }

    fn hello(&mut self, version: u32) -> DaemonHello {
        self.exchange(&format!(r#"{{"type":"hello","version":{version}}}"#))
    }

    fn handshake(&mut self) {
        assert_eq!(
            self.hello(PROTOCOL_VERSION),
            DaemonHello::Hello {
                version: PROTOCOL_VERSION
            }
        );
    }

    fn request(&mut self, request: &Request) -> Response {
        self.exchange(&serde_json::to_string(request).unwrap())
    }

    fn file(&mut self, title: &str) -> SessionId {
        match self.request(&Request::Create(annotate_session(title, "/repo"))) {
            Response::Created { id } => id,
            other => panic!("expected created, got {other:?}"),
        }
    }

    fn receive<T: DeserializeOwned>(&mut self) -> T {
        let mut line = String::new();
        self.reader.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    fn send_tolerating_close<T: DeserializeOwned>(&mut self, bytes: &[u8]) -> T {
        let mut writer = self.writer.try_clone().unwrap();
        let bytes = bytes.to_vec();
        let sender = std::thread::spawn(move || {
            let _ = writer.write_all(&bytes);
        });
        let mut reply = String::new();
        self.reader.read_line(&mut reply).unwrap();
        sender.join().unwrap();
        serde_json::from_str(&reply).unwrap()
    }

    fn is_closed(&mut self) -> bool {
        let mut rest = String::new();
        self.reader.read_line(&mut rest).unwrap() == 0
    }
}

fn start_on(home: &Home) -> Result<Daemon, StartError> {
    Daemon::start(
        &Config::new(home.clone()),
        Arc::new(SystemClock),
        Arc::new(SilentNotifier),
    )
}

fn expect_error(response: Response) -> (ErrorCode, String) {
    match response {
        Response::Error { code, message } => (code, message),
        other => panic!("expected an error, got {other:?}"),
    }
}

fn expect_hello_error(reply: DaemonHello) -> (ErrorCode, String) {
    match reply {
        DaemonHello::Error { code, message } => (code, message),
        other => panic!("expected a hello error, got {other:?}"),
    }
}

#[test]
fn hello_with_the_current_version_is_answered_with_it() {
    let daemon = TestDaemon::start();

    connect(&daemon).handshake();
}

#[test]
fn mismatched_version_is_rejected_naming_both_versions_and_closed() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);

    let reply = connection.hello(999);

    assert_eq!(
        reply,
        DaemonHello::VersionMismatch(VersionMismatch {
            client: 999,
            daemon: PROTOCOL_VERSION
        })
    );
    assert!(connection.is_closed());
}

#[test]
fn an_oversized_hello_is_rejected_and_closed() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);

    let (code, message) = expect_hello_error(connection.send_tolerating_close(&[b'a'; 4096]));

    assert_eq!(code, ErrorCode::RequestTooLarge);
    assert!(message.starts_with("hello exceeds"), "{message}");
    assert!(connection.is_closed());
}

#[test]
fn a_request_before_hello_is_rejected_and_closed() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);

    let (code, message) = expect_hello_error(connection.exchange(r#"{"type":"list"}"#));

    assert_eq!(code, ErrorCode::MalformedRequest);
    assert!(message.starts_with("expected hello"), "{message}");
    assert!(connection.is_closed());
}

#[test]
fn get_of_an_unknown_session_is_an_error() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();

    let (code, message) = expect_error(connection.exchange(r#"{"type":"get","id":"ob-zzzzzz"}"#));

    assert_eq!(code, ErrorCode::UnknownSession);
    assert_eq!(message, "unknown session ob-zzzzzz");
}

#[test]
fn a_malformed_request_is_answered_and_the_connection_stays_usable() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();

    let (code, message) = expect_error(connection.exchange(r#"{"type":"get","id":"../../etc"}"#));
    let list: Response = connection.exchange(r#"{"type":"list"}"#);

    assert_eq!(code, ErrorCode::MalformedRequest);
    assert!(message.starts_with("malformed request"), "{message}");
    assert_eq!(list, Response::Sessions { sessions: vec![] });
}

#[test]
fn only_a_review_is_filed_with_a_description() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();

    let (code, message) = expect_error(connection.request(&Request::Create(NewSession {
        description: Some("Read the intro first.\n".to_owned()),
        ..annotate_session("Spec", "/repo")
    })));
    let reviewed = connection.request(&Request::Create(NewSession {
        description: Some("Start with `a.txt`.\n".to_owned()),
        ..review_session("Diff", "/repo")
    }));

    assert_eq!(code, ErrorCode::MalformedRequest);
    assert_eq!(
        message,
        "malformed request: only a review carries a description"
    );
    let Response::Created { id } = reviewed else {
        panic!("a described review was not created: {reviewed:?}");
    };
    assert_eq!(listed_sessions(&mut connection), [id]);
}

#[test]
fn a_blank_description_is_not_filed() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();

    let (code, message) = expect_error(connection.request(&Request::Create(NewSession {
        description: Some(" \n\n".to_owned()),
        ..review_session("Diff", "/repo")
    })));

    assert_eq!(code, ErrorCode::MalformedRequest);
    assert_eq!(
        message,
        "malformed request: a description must not be blank"
    );
    assert_eq!(listed_sessions(&mut connection), []);
}

#[test]
fn a_request_over_the_size_limit_is_rejected_and_closed() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();

    let (code, message) =
        expect_error(connection.send_tolerating_close(&vec![b'a'; MAX_REQUEST_BYTES + 1]));

    assert_eq!(code, ErrorCode::RequestTooLarge);
    assert_eq!(
        message,
        format!("request exceeds the {MAX_REQUEST_BYTES} byte limit")
    );
    assert!(connection.is_closed());
}

#[test]
fn a_non_utf8_request_is_answered_and_the_connection_stays_usable() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();

    let (code, message) = expect_error(connection.exchange_bytes(b"\xff\xfe\n"));
    let list: Response = connection.exchange(r#"{"type":"list"}"#);

    assert_eq!(code, ErrorCode::MalformedRequest);
    assert_eq!(message, "malformed request: message is not valid UTF-8");
    assert_eq!(list, Response::Sessions { sessions: vec![] });
}

#[test]
fn a_second_daemon_on_the_same_home_refuses_to_start() {
    let daemon = TestDaemon::start();
    let runtime = Runtime::new().unwrap();
    let _context = runtime.enter();

    let second = start_on(&daemon.home());

    assert!(matches!(second, Err(StartError::AlreadyRunning { .. })));
    connect(&daemon).handshake();
}

#[test]
fn a_stale_socket_from_a_dead_daemon_is_replaced() {
    let root = tempfile::tempdir().unwrap();
    let home = Home::new(root.path());
    drop(std::os::unix::net::UnixListener::bind(home.socket()).unwrap());
    assert!(home.socket().exists());
    let runtime = Runtime::new().unwrap();
    let _context = runtime.enter();

    assert!(start_on(&home).is_ok());
}

fn subscribed_sessions(response: Response) -> Vec<SessionId> {
    match response {
        Response::Subscribed { sessions } => sessions
            .into_iter()
            .map(|session| session.metadata.id)
            .collect(),
        other => panic!("expected subscribed, got {other:?}"),
    }
}

#[test]
fn subscribe_answers_with_the_current_sessions_then_streams_new_ones() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let existing = filer.file("Existing");
    let mut subscriber = connect(&daemon);
    subscriber.handshake();

    let current = subscribed_sessions(subscriber.request(&Request::Subscribe));
    let filed_later = filer.file("Later");
    let event: Event = subscriber.receive();

    assert_eq!(current, [existing]);
    let Event::Created { session } = event else {
        panic!("expected created, got {event:?}");
    };
    assert_eq!(session.metadata.id, filed_later);
    assert_eq!(session.metadata.filing.title.as_str(), "Later");
    assert!(session.is_pending());
}

#[test]
fn every_subscriber_receives_each_created_session() {
    let daemon = TestDaemon::start();
    let mut subscribers: Vec<_> = (0..2)
        .map(|_| {
            let mut subscriber = connect(&daemon);
            subscriber.handshake();
            assert_eq!(
                subscribed_sessions(subscriber.request(&Request::Subscribe)),
                []
            );
            subscriber
        })
        .collect();
    let mut filer = connect(&daemon);
    filer.handshake();

    let id = filer.file("Spec");

    for subscriber in &mut subscribers {
        let event: Event = subscriber.receive();
        let Event::Created { session } = event else {
            panic!("expected created, got {event:?}");
        };
        assert_eq!(session.metadata.id, id);
    }
}

#[test]
fn a_decision_streams_to_subscribers_and_marks_the_session_decided_in_later_subscriptions() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let id = filer.file("Spec");
    let mut subscriber = connect(&daemon);
    subscriber.handshake();
    let Response::Subscribed { sessions } = subscriber.request(&Request::Subscribe) else {
        panic!("expected subscribed");
    };
    assert!(sessions.iter().all(|session| session.is_pending()));
    daemon.clock().set("2027-03-04T05:06:07Z".parse().unwrap());
    let decision = annotate_decision("2027-03-04T05:06:07Z");

    filer.request(&Request::Decide {
        id: id.clone(),
        ruling: decision.ruling.clone(),
    });
    let event: Event = subscriber.receive();
    let mut resubscriber = connect(&daemon);
    resubscriber.handshake();
    let resubscribed = resubscriber.request(&Request::Subscribe);

    let Event::Decided { session } = event else {
        panic!("expected decided, got {event:?}");
    };
    assert_eq!(session.metadata.id, id);
    assert_eq!(session.decision, Some(decision));
    assert_eq!(
        resubscribed,
        Response::Subscribed {
            sessions: vec![session]
        }
    );
}

#[test]
fn a_request_after_subscribing_closes_the_connection() {
    let daemon = TestDaemon::start();
    let mut subscriber = connect(&daemon);
    subscriber.handshake();
    subscribed_sessions(subscriber.request(&Request::Subscribe));

    writeln!(subscriber.writer, r#"{{"type":"list"}}"#).unwrap();

    assert!(subscriber.is_closed());
}

#[test]
fn a_created_session_is_stamped_with_the_daemon_clock() {
    let daemon = TestDaemon::start();
    let filed_at: jiff::Timestamp = "2027-03-04T05:06:07Z".parse().unwrap();
    daemon.clock().set(filed_at);
    let mut connection = connect(&daemon);
    connection.handshake();

    let id = connection.file("Spec");
    let response = connection.request(&Request::Get { id });

    match response {
        Response::Session { session } => assert_eq!(session.summary.metadata.created_at, filed_at),
        other => panic!("expected a session, got {other:?}"),
    }
}

#[test]
fn creating_a_session_notifies_the_reviewer() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();

    let id = connection.file("Spec");

    let notified: Vec<_> = daemon
        .notifier()
        .wait_for_created(1)
        .into_iter()
        .map(|session| session.metadata.id)
        .collect();
    assert_eq!(notified, [id]);
}

#[test]
fn a_filed_session_is_pending_until_decided() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();
    let id = connection.file("Spec");

    let response = connection.request(&Request::Decision { id });

    assert_eq!(response, Response::Pending);
}

#[test]
fn a_decision_is_stamped_stored_and_answered_to_every_later_ask() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let id = filer.file("Spec");
    let decided_at: jiff::Timestamp = "2027-03-04T05:06:07Z".parse().unwrap();
    daemon.clock().set(decided_at);
    let expected = annotate_decision("2027-03-04T05:06:07Z");
    let mut decider = connect(&daemon);
    decider.handshake();

    let decided = decider.request(&Request::Decide {
        id: id.clone(),
        ruling: expected.ruling.clone(),
    });
    let asked_twice = [
        filer.request(&Request::Decision { id: id.clone() }),
        filer.request(&Request::Decision { id: id.clone() }),
    ];

    let answer = Response::Decided {
        decision: expected.clone(),
    };
    assert_eq!(decided, answer);
    assert_eq!(asked_twice, [answer.clone(), answer]);
    assert_eq!(daemon.stored_decision(&id), expected);
}

#[test]
fn a_second_decide_is_rejected_and_the_first_decision_stands() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();
    let id = connection.file("Spec");
    let first = connection.request(&Request::Decide {
        id: id.clone(),
        ruling: annotate_decision("2026-11-29T12:00:00Z").ruling,
    });

    let (code, message) = expect_error(connection.request(&Request::Decide {
        id: id.clone(),
        ruling: Ruling {
            verdict: Verdict::Dismissed,
            comment: None,
            annotations: Vec::new(),
        },
    }));
    let standing = connection.request(&Request::Decision { id: id.clone() });

    assert_eq!(code, ErrorCode::AlreadyDecided);
    assert_eq!(message, format!("session {id} is already decided"));
    assert_eq!(standing, first);
}

#[test]
fn a_ruling_anchored_for_another_kind_of_session_is_a_malformed_request() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();
    let id = connection.file("Spec");

    let (code, message) = expect_error(connection.request(&Request::Decide {
        id: id.clone(),
        ruling: review_decision("2026-11-29T12:00:00Z").ruling,
    }));
    let standing = connection.request(&Request::Decision { id: id.clone() });

    assert_eq!(code, ErrorCode::MalformedRequest);
    assert_eq!(
        message,
        format!(
            "malformed request: session {id} cannot take this decision: an annotation on an annotate session must anchor `file` and `lines`"
        )
    );
    assert_eq!(standing, Response::Pending);
}

#[test]
fn deciding_or_asking_after_an_unknown_session_is_an_error() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();
    let unknown = session_id("ob-zzzzzz");

    let decided = expect_error(connection.request(&Request::Decide {
        id: unknown.clone(),
        ruling: annotate_decision("2026-11-29T12:00:00Z").ruling,
    }));
    let asked = expect_error(connection.request(&Request::Decision { id: unknown }));

    let expected = (
        ErrorCode::UnknownSession,
        "unknown session ob-zzzzzz".to_owned(),
    );
    assert_eq!([decided, asked], [expected.clone(), expected]);
}

fn listed_sessions(connection: &mut RawConnection) -> Vec<SessionId> {
    match connection.request(&Request::List) {
        Response::Sessions { sessions } => sessions
            .into_iter()
            .map(|session| session.metadata.id)
            .collect(),
        other => panic!("expected sessions, got {other:?}"),
    }
}

#[test]
fn a_corrupt_session_directory_is_skipped_at_startup_and_left_on_disk() {
    let mut daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let intact = filer.file("Intact");
    let corrupt = filer.file("Corrupt");
    drop(filer);
    daemon.stop();
    let corrupt_record = daemon.session_dir(&corrupt).join("session.json");
    std::fs::write(&corrupt_record, b"not json").unwrap();
    let staged_in_corrupt = daemon.session_dir(&corrupt).join(".staging-decision.json");
    std::fs::write(&staged_in_corrupt, b"{").unwrap();

    daemon.restart();

    let mut client = connect(&daemon);
    client.handshake();
    assert_eq!(listed_sessions(&mut client), [intact]);
    let (code, _) = expect_error(client.request(&Request::Get {
        id: corrupt.clone(),
    }));
    assert_eq!(code, ErrorCode::UnknownSession);
    assert_eq!(std::fs::read(&corrupt_record).unwrap(), b"not json");
    assert!(staged_in_corrupt.exists());
}

#[test]
fn stray_staging_files_from_an_interrupted_write_are_removed_at_startup() {
    let mut daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let id = filer.file("Filed");
    drop(filer);
    daemon.stop();
    let interrupted_create = daemon.sessions_dir().join(".staging-ob-zzzzzz");
    std::fs::create_dir(&interrupted_create).unwrap();
    std::fs::write(interrupted_create.join("session.json"), b"{").unwrap();
    let interrupted_decide = daemon.session_dir(&id).join(".staging-decision.json");
    std::fs::write(&interrupted_decide, b"{").unwrap();

    daemon.restart();

    assert_eq!(daemon.session_dir_names(), [id.as_str()]);
    assert!(!interrupted_decide.exists());
    let mut client = connect(&daemon);
    client.handshake();
    assert_eq!(listed_sessions(&mut client), [id]);
}

const DECIDED_AT: &str = "2027-03-04T05:06:07Z";
const BEYOND_RETENTION: &str = "2027-04-04T05:06:07Z";

fn file_pending_and_decided(daemon: &TestDaemon) -> (SessionId, SessionId) {
    let mut filer = connect(daemon);
    filer.handshake();
    let pending = filer.file("Pending");
    let decided = filer.file("Decided");
    daemon.clock().set(DECIDED_AT.parse().unwrap());
    filer.request(&Request::Decide {
        id: decided.clone(),
        ruling: annotate_decision(DECIDED_AT).ruling,
    });
    (pending, decided)
}

#[test]
fn decided_sessions_older_than_the_retention_are_deleted_at_startup() {
    let mut daemon = TestDaemon::start();
    let (pending, decided) = file_pending_and_decided(&daemon);
    daemon.stop();
    daemon.clock().set(BEYOND_RETENTION.parse().unwrap());

    daemon.restart();

    assert_eq!(daemon.session_dir_names(), [pending.as_str()]);
    assert!(!daemon.session_dir(&decided).exists());
    let mut client = connect(&daemon);
    client.handshake();
    assert_eq!(listed_sessions(&mut client), [pending]);
}

#[test]
fn decided_sessions_within_the_retention_survive_a_restart() {
    let mut daemon = TestDaemon::start();
    let (pending, decided) = file_pending_and_decided(&daemon);
    daemon.stop();
    daemon.clock().set("2027-04-02T05:06:07Z".parse().unwrap());

    daemon.restart();

    let mut client = connect(&daemon);
    client.handshake();
    let mut listed = listed_sessions(&mut client);
    listed.sort();
    let mut expected = vec![pending, decided];
    expected.sort();
    assert_eq!(listed, expected);
}

#[test]
fn subscribers_are_told_when_a_running_daemon_prunes_a_decided_session() {
    let daemon = TestDaemon::start_pruning_every(std::time::Duration::from_millis(20));
    let (pending, decided) = file_pending_and_decided(&daemon);
    let mut subscriber = connect(&daemon);
    subscriber.handshake();
    assert_eq!(
        subscribed_sessions(subscriber.request(&Request::Subscribe)).len(),
        2
    );

    daemon.clock().set(BEYOND_RETENTION.parse().unwrap());

    let event: Event = subscriber.receive();
    assert_eq!(event, Event::Pruned { id: decided });
    let mut client = connect(&daemon);
    client.handshake();
    assert_eq!(listed_sessions(&mut client), [pending]);
}
