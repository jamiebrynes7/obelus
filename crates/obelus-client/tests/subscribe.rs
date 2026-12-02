use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use obelus_client::{Client, ClientError, ConnectOptions, Events};
use obelus_protocol::test_support::annotate_session;
use obelus_protocol::{Event, SessionId};
use obelusd::test_support::TestDaemon;

fn connect(daemon: &TestDaemon) -> Client {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket())).unwrap()
}

const EVENT_DEADLINE: Duration = Duration::from_secs(10);

fn receive_within_deadline(mut events: Events) -> Result<Event, ClientError> {
    let (received, receiving) = mpsc::channel();
    thread::spawn(move || {
        let _receiver_gone = received.send(events.receive());
    });
    receiving
        .recv_timeout(EVENT_DEADLINE)
        .expect("no event or disconnect arrived before the deadline")
}

fn file(daemon: &TestDaemon, title: &str) -> SessionId {
    connect(daemon)
        .create(annotate_session(title, "/repo"))
        .unwrap()
}

#[test]
fn subscribing_yields_the_filed_sessions_then_each_new_one() {
    let daemon = TestDaemon::start();
    let existing = file(&daemon, "Existing");

    let (sessions, events) = connect(&daemon).subscribe().unwrap();
    let filed_later = file(&daemon, "Later");

    assert_eq!(
        sessions
            .into_iter()
            .map(|session| session.metadata.id)
            .collect::<Vec<_>>(),
        [existing]
    );
    let event = receive_within_deadline(events).unwrap();
    let Event::Created { session } = event else {
        panic!("expected created, got {event:?}");
    };
    assert_eq!(session.metadata.id, filed_later);
}

#[test]
fn events_report_a_disconnect_when_the_daemon_stops() {
    let mut daemon = TestDaemon::start();
    let (_, events) = connect(&daemon).subscribe().unwrap();

    daemon.stop();

    assert!(matches!(
        receive_within_deadline(events),
        Err(ClientError::Disconnected)
    ));
}
