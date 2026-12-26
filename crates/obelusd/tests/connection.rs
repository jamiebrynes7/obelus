use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::Arc;

use obelus_protocol::test_support::{
    annotate_decision, annotate_session, gif_header, image_details, png_header, review_decision,
    review_session, session_id,
};
use obelus_protocol::{
    Attachment, AttachmentData, AttachmentDeclaration, AttachmentKind, DaemonHello, ErrorCode,
    Event, Home, MAX_REQUEST_BYTES, NewSession, PROTOCOL_VERSION, Request, Response, Ruling,
    SessionId, SessionSummary, Verdict, VersionMismatch,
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
        description: Some("Read the intro first.\n".parse().unwrap()),
        ..annotate_session("Spec", "/repo")
    })));
    let reviewed = connection.request(&Request::Create(NewSession {
        description: Some("Start with `a.txt`.\n".parse().unwrap()),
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

    let mut create =
        serde_json::to_value(Request::Create(review_session("Diff", "/repo"))).unwrap();
    create["description"] = " \n\n".into();

    let (code, message) = expect_error(connection.exchange(&create.to_string()));

    assert_eq!(code, ErrorCode::MalformedRequest);
    assert!(
        message.starts_with("malformed request: a description must not be blank"),
        "{message}"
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
fn deciding_a_session_reaches_the_notifier() {
    let daemon = TestDaemon::start();
    let (_pending, decided) = file_pending_and_decided(&daemon);

    let notified: Vec<_> = daemon
        .notifier()
        .wait_for_decided(1)
        .into_iter()
        .map(|session| session.metadata.id)
        .collect();
    assert_eq!(notified, [decided]);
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

fn mark(connection: &mut RawConnection, id: &SessionId, read: bool) -> Response {
    connection.request(&Request::Mark {
        id: id.clone(),
        read,
    })
}

fn marked_event(subscriber: &mut RawConnection) -> SessionSummary {
    let event: Event = subscriber.receive();
    let Event::Marked { session } = event else {
        panic!("expected marked, got {event:?}");
    };
    session
}

#[test]
fn each_change_of_read_state_streams_to_subscribers_once_and_survives_a_restart() {
    let mut daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let id = filer.file("Spec");
    let mut subscriber = connect(&daemon);
    subscriber.handshake();
    let Response::Subscribed { sessions } = subscriber.request(&Request::Subscribe) else {
        panic!("expected subscribed");
    };
    let read_at: jiff::Timestamp = "2027-03-04T05:06:07Z".parse().unwrap();
    let read_again_at: jiff::Timestamp = "2027-03-04T06:00:00Z".parse().unwrap();
    daemon.clock().set(read_at);

    let mut replies = vec![
        mark(&mut filer, &id, true),
        mark(&mut filer, &id, true),
        mark(&mut filer, &id, false),
        mark(&mut filer, &id, false),
    ];
    daemon.clock().set(read_again_at);
    replies.push(mark(&mut filer, &id, true));
    let events = [0; 3].map(|_| marked_event(&mut subscriber).read_at);
    daemon.stop();
    daemon.restart();
    let mut client = connect(&daemon);
    client.handshake();
    let Response::Sessions { sessions: listed } = client.request(&Request::List) else {
        panic!("expected sessions");
    };

    assert_eq!(sessions[0].read_at, None);
    assert_eq!(replies, vec![Response::Marked; 5]);
    assert_eq!(events, [Some(read_at), None, Some(read_again_at)]);
    assert_eq!(listed[0].read_at, Some(read_again_at));
}

#[test]
fn marking_a_decided_or_unknown_session_is_an_error() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();
    let decided = connection.file("Spec");
    connection.request(&Request::Decide {
        id: decided.clone(),
        ruling: annotate_decision("2026-11-29T12:00:00Z").ruling,
    });
    let unknown = session_id("ob-zzzzzz");

    let refused = expect_error(mark(&mut connection, &decided, true));
    let missing = expect_error(mark(&mut connection, &unknown, true));

    assert_eq!(
        refused,
        (
            ErrorCode::AlreadyDecided,
            format!("session {decided} is already decided")
        )
    );
    assert_eq!(
        missing,
        (
            ErrorCode::UnknownSession,
            "unknown session ob-zzzzzz".to_owned()
        )
    );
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

#[test]
fn pruning_a_session_reaches_the_notifier() {
    let daemon = TestDaemon::start_pruning_every(std::time::Duration::from_millis(20));
    let (_pending, decided) = file_pending_and_decided(&daemon);

    daemon.clock().set(BEYOND_RETENTION.parse().unwrap());

    assert_eq!(daemon.notifier().wait_for_pruned(1), [decided]);
}

fn image_declarations(names: &[&str]) -> Vec<AttachmentDeclaration> {
    names
        .iter()
        .map(|name| AttachmentDeclaration {
            name: (*name).to_owned(),
            kind: AttachmentKind::Image,
        })
        .collect()
}

fn doc_with_images(names: &[&str]) -> NewSession {
    NewSession {
        attachments: image_declarations(names),
        ..annotate_session("Doc with images", "/repo")
    }
}

impl RawConnection {
    fn stage(&mut self, names: &[&str]) -> SessionId {
        match self.request(&Request::Create(doc_with_images(names))) {
            Response::Created { id } => id,
            other => panic!("expected created, got {other:?}"),
        }
    }

    fn attach(&mut self, id: &SessionId, name: &str, bytes: Vec<u8>) -> Response {
        self.request(&Request::Attach {
            id: id.clone(),
            name: name.to_owned(),
            data: AttachmentData::new(bytes),
        })
    }

    fn commit(&mut self, id: &SessionId) -> Response {
        self.request(&Request::Commit { id: id.clone() })
    }

    fn file_with_images(&mut self, images: &[(&str, Vec<u8>)]) -> SessionId {
        let names: Vec<&str> = images.iter().map(|(name, _)| *name).collect();
        let id = self.stage(&names);
        for (name, bytes) in images {
            assert_eq!(self.attach(&id, name, bytes.clone()), Response::Attached);
        }
        assert_eq!(self.commit(&id), Response::Committed);
        id
    }
}

fn expect_malformed(response: Response, mentioning: &str) {
    let (code, message) = expect_error(response);
    assert_eq!(code, ErrorCode::MalformedRequest, "{message}");
    assert!(message.contains(mentioning), "{message}");
}

fn expect_unknown_session(response: Response) {
    let (code, message) = expect_error(response);
    assert_eq!(code, ErrorCode::UnknownSession, "{message}");
}

fn wait_until(condition: impl Fn() -> bool) {
    let deadline = std::time::Instant::now() + REPLY_TIMEOUT;
    while !condition() {
        assert!(
            std::time::Instant::now() < deadline,
            "condition not met within {REPLY_TIMEOUT:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn create_attach_commit_publishes_the_session_with_its_attachments() {
    let daemon = TestDaemon::start();
    let mut subscriber = connect(&daemon);
    subscriber.handshake();
    subscribed_sessions(subscriber.request(&Request::Subscribe));
    let mut filer = connect(&daemon);
    filer.handshake();

    let id = filer.file_with_images(&[
        ("shots/queue.png", png_header(640, 480)),
        ("b.gif", gif_header(3, 2)),
    ]);

    let Event::Created { session } = subscriber.receive() else {
        panic!("expected a created event");
    };
    assert_eq!(session.metadata.id, id);
    let Response::Session { session } = filer.request(&Request::Get { id: id.clone() }) else {
        panic!("expected the session");
    };
    assert_eq!(
        session.attachments,
        [
            Attachment {
                name: "b.gif".to_owned(),
                details: image_details(3, 2),
            },
            Attachment {
                name: "shots/queue.png".to_owned(),
                details: image_details(640, 480),
            },
        ]
    );
    assert_eq!(
        filer.request(&Request::Attachment {
            id: id.clone(),
            name: "shots/queue.png".to_owned(),
        }),
        Response::Attachment {
            kind: AttachmentKind::Image,
            data: AttachmentData::new(png_header(640, 480)),
        }
    );
    assert_eq!(listed_sessions(&mut filer), [id]);
}

#[test]
fn a_staged_session_is_invisible_until_committed() {
    let daemon = TestDaemon::start();
    let mut subscriber = connect(&daemon);
    subscriber.handshake();
    subscribed_sessions(subscriber.request(&Request::Subscribe));
    let mut filer = connect(&daemon);
    filer.handshake();

    let staged = filer.stage(&["a.png"]);
    assert_eq!(
        filer.attach(&staged, "a.png", png_header(1, 1)),
        Response::Attached
    );

    assert_eq!(listed_sessions(&mut filer), []);
    expect_unknown_session(filer.request(&Request::Get { id: staged.clone() }));
    let mut late_subscriber = connect(&daemon);
    late_subscriber.handshake();
    assert_eq!(
        subscribed_sessions(late_subscriber.request(&Request::Subscribe)),
        []
    );
    let published = filer.file("Published");
    let Event::Created { session } = subscriber.receive() else {
        panic!("expected a created event");
    };
    assert_eq!(session.metadata.id, published);
}

#[test]
fn closing_the_connection_before_commit_discards_the_staged_session() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let staged = filer.stage(&["a.png", "b.png"]);
    assert_eq!(
        filer.attach(&staged, "a.png", png_header(1, 1)),
        Response::Attached
    );
    assert!(!daemon.session_dir_names().is_empty());

    drop(filer);

    wait_until(|| daemon.session_dir_names().is_empty());
    let mut client = connect(&daemon);
    client.handshake();
    assert_eq!(listed_sessions(&mut client), []);
}

#[test]
fn a_connection_that_subscribes_after_staging_discards_it_when_closed() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    filer.stage(&["a.png"]);
    subscribed_sessions(filer.request(&Request::Subscribe));
    assert!(!daemon.session_dir_names().is_empty());

    drop(filer);

    wait_until(|| daemon.session_dir_names().is_empty());
}

#[test]
fn another_connection_cannot_attach_to_or_commit_a_staged_session() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let staged = filer.stage(&["a.png"]);
    let mut intruder = connect(&daemon);
    intruder.handshake();

    expect_unknown_session(intruder.attach(&staged, "a.png", png_header(1, 1)));
    expect_unknown_session(intruder.commit(&staged));

    assert_eq!(
        filer.attach(&staged, "a.png", png_header(1, 1)),
        Response::Attached
    );
    assert_eq!(filer.commit(&staged), Response::Committed);
}

#[test]
fn attach_or_commit_of_an_unknown_or_committed_session_is_unknown() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let committed = filer.file_with_images(&[("a.png", png_header(1, 1))]);
    let published = filer.file("Published");

    for id in [committed, published, session_id("ob-zzzzzz")] {
        expect_unknown_session(filer.attach(&id, "a.png", png_header(1, 1)));
        expect_unknown_session(filer.commit(&id));
    }
}

#[test]
fn commit_with_attachments_missing_is_refused_and_the_session_stays_staged() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let staged = filer.stage(&["a.png", "b.png", "c.png"]);
    assert_eq!(
        filer.attach(&staged, "b.png", png_header(1, 1)),
        Response::Attached
    );

    expect_malformed(filer.commit(&staged), "a.png, c.png");

    assert_eq!(listed_sessions(&mut filer), []);
    assert_eq!(
        filer.attach(&staged, "a.png", png_header(1, 1)),
        Response::Attached
    );
    assert_eq!(
        filer.attach(&staged, "c.png", png_header(1, 1)),
        Response::Attached
    );
    assert_eq!(filer.commit(&staged), Response::Committed);
}

#[test]
fn an_undeclared_or_repeated_attachment_is_malformed() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let staged = filer.stage(&["a.png"]);
    assert_eq!(
        filer.attach(&staged, "a.png", png_header(1, 1)),
        Response::Attached
    );

    expect_malformed(
        filer.attach(&staged, "other.png", png_header(1, 1)),
        "\"other.png\" was not declared",
    );
    expect_malformed(
        filer.attach(&staged, "a.png", png_header(1, 1)),
        "\"a.png\" is already attached",
    );
}

#[test]
fn an_attachment_whose_bytes_are_not_a_usable_image_is_unusable_content() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let staged = filer.stage(&["b.svg"]);

    let (code, message) = expect_error(filer.attach(&staged, "b.svg", b"<svg/>".to_vec()));

    assert_eq!(code, ErrorCode::UnusableContent, "{message}");
    assert!(
        message.contains("attachment \"b.svg\" is not a usable image: unsupported format"),
        "{message}"
    );
    assert_eq!(
        filer.attach(&staged, "b.svg", png_header(1, 1)),
        Response::Attached
    );
}

#[test]
fn an_attachment_whose_image_has_no_area_is_unusable_content() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let staged = filer.stage(&["b.png"]);

    let (code, message) = expect_error(filer.attach(&staged, "b.png", png_header(0, 480)));

    assert_eq!(code, ErrorCode::UnusableContent, "{message}");
    assert!(
        message.contains(
            "attachment \"b.png\" is not a usable image: image without area: 0x480 pixels"
        ),
        "{message}"
    );
}

#[test]
fn a_create_declaring_attachments_for_a_review_or_twice_is_malformed() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let review = NewSession {
        attachments: image_declarations(&["a.png"]),
        ..review_session("Diff", "/repo")
    };

    expect_malformed(
        filer.request(&Request::Create(review)),
        "a review carries no attachments",
    );
    expect_malformed(
        filer.request(&Request::Create(doc_with_images(&["a.png", "a.png"]))),
        "\"a.png\" is declared twice",
    );
    assert!(daemon.session_dir_names().is_empty());
}

#[test]
fn asking_for_an_unknown_attachment_is_malformed_and_of_an_unknown_session_is_unknown() {
    let daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let id = filer.file_with_images(&[("a.png", png_header(1, 1))]);

    expect_malformed(
        filer.request(&Request::Attachment {
            id,
            name: "missing.png".to_owned(),
        }),
        "no attachment named \"missing.png\"",
    );
    expect_unknown_session(filer.request(&Request::Attachment {
        id: session_id("ob-zzzzzz"),
        name: "a.png".to_owned(),
    }));
}

#[test]
fn attachments_survive_a_restart() {
    let mut daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let id = filer.file_with_images(&[("a.png", png_header(4, 5))]);
    drop(filer);

    daemon.restart();

    let mut client = connect(&daemon);
    client.handshake();
    assert_eq!(
        client.request(&Request::Attachment {
            id,
            name: "a.png".to_owned(),
        }),
        Response::Attachment {
            kind: AttachmentKind::Image,
            data: AttachmentData::new(png_header(4, 5)),
        }
    );
}

#[test]
fn a_session_staged_when_the_daemon_stopped_is_discarded_at_startup() {
    let mut daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let staged = filer.stage(&["a.png"]);
    assert_eq!(
        filer.attach(&staged, "a.png", png_header(1, 1)),
        Response::Attached
    );
    assert!(!daemon.session_dir_names().is_empty());

    daemon.restart();

    assert_eq!(daemon.session_dir_names(), Vec::<String>::new());
    let mut client = connect(&daemon);
    client.handshake();
    expect_unknown_session(client.commit(&staged));
}

#[test]
fn a_session_whose_attachments_are_unreadable_or_missing_is_skipped_at_startup() {
    let mut daemon = TestDaemon::start();
    let mut filer = connect(&daemon);
    filer.handshake();
    let intact = filer.file_with_images(&[("a.png", png_header(1, 1))]);
    let bad_manifest = filer.file_with_images(&[("a.png", png_header(1, 1))]);
    let missing_file = filer.file_with_images(&[("a.png", png_header(1, 1))]);
    drop(filer);
    daemon.stop();
    std::fs::write(
        daemon.session_dir(&bad_manifest).join("attachments.json"),
        b"not json",
    )
    .unwrap();
    std::fs::remove_file(daemon.session_dir(&missing_file).join("attachments/0")).unwrap();

    daemon.restart();

    let mut client = connect(&daemon);
    client.handshake();
    assert_eq!(listed_sessions(&mut client), [intact]);
    assert!(daemon.session_dir(&bad_manifest).exists());
    assert!(daemon.session_dir(&missing_file).exists());
}

fn ruling_on_image_region(image: &str, region: [u32; 4]) -> Ruling {
    serde_json::from_value(serde_json::json!({
        "decision": "changes_requested",
        "annotations": [{
            "file": "/repo/doc.md",
            "lines": [3, 3],
            "image": image,
            "region": region,
            "quote": "![queue](shots/queue.png)",
            "comment": "this row's spacing is off",
        }],
    }))
    .unwrap()
}

#[test]
fn a_ruling_on_an_image_region_is_kept_when_it_fits_an_attached_image() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();
    let id = connection.file_with_images(&[("shots/queue.png", png_header(640, 480))]);
    let ruling = ruling_on_image_region("shots/queue.png", [600, 400, 40, 80]);

    let decided = connection.request(&Request::Decide {
        id: id.clone(),
        ruling: ruling.clone(),
    });

    let Response::Decided { decision } = decided else {
        panic!("expected the decision, got {decided:?}");
    };
    assert_eq!(decision.ruling, ruling);
    assert_eq!(
        connection.request(&Request::Decision { id }),
        Response::Decided { decision }
    );
}

#[test]
fn a_ruling_on_an_image_region_that_does_not_fit_is_a_malformed_request() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();
    let id = connection.file_with_images(&[("shots/queue.png", png_header(640, 480))]);

    for (ruling, mentioning) in [
        (
            ruling_on_image_region("shots/other.png", [0, 0, 1, 1]),
            "is not one of the session's attachments",
        ),
        (
            ruling_on_image_region("shots/queue.png", [600, 400, 41, 80]),
            "extends past its image",
        ),
    ] {
        expect_malformed(
            connection.request(&Request::Decide {
                id: id.clone(),
                ruling,
            }),
            mentioning,
        );
    }
    assert_eq!(
        connection.request(&Request::Decision { id }),
        Response::Pending
    );
}

#[test]
fn a_region_without_area_or_on_a_review_is_a_malformed_request() {
    let daemon = TestDaemon::start();
    let mut connection = connect(&daemon);
    connection.handshake();
    let annotate = connection.file_with_images(&[("shots/queue.png", png_header(640, 480))]);
    let review = match connection.request(&Request::Create(review_session("Diff", "/repo"))) {
        Response::Created { id } => id,
        other => panic!("expected created, got {other:?}"),
    };

    let mut without_area = serde_json::to_value(Request::Decide {
        id: annotate.clone(),
        ruling: ruling_on_image_region("shots/queue.png", [0, 0, 1, 1]),
    })
    .unwrap();
    without_area["annotations"][0]["region"] = serde_json::json!([0, 0, 0, 1]);
    expect_malformed(
        connection.exchange(&without_area.to_string()),
        "width and height are at least 1",
    );
    expect_malformed(
        connection.request(&Request::Decide {
            id: review.clone(),
            ruling: ruling_on_image_region("shots/queue.png", [0, 0, 1, 1]),
        }),
        "cannot take this decision",
    );
    for id in [annotate, review] {
        assert_eq!(
            connection.request(&Request::Decision { id }),
            Response::Pending
        );
    }
}
