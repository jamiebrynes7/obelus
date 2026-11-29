use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use obelus_client::{Client, ClientError, Events};
use obelus_protocol::{Event, Filing, NewSession, SessionId, Subject, Title};
use obelusd::test_support::TestDaemon;

fn connect(daemon: &TestDaemon) -> Client {
    Client::connect(&daemon.home().socket()).unwrap()
}

const EVENT_DEADLINE: Duration = Duration::from_secs(10);

fn receive_within_deadline(mut events: Events) -> Result<Event, ClientError> {
    let (received, receiving) = mpsc::channel();
    thread::spawn(move || received.send(events.receive()));
    receiving
        .recv_timeout(EVENT_DEADLINE)
        .expect("no event or disconnect arrived before the deadline")
}

fn file(daemon: &TestDaemon, title: &str) -> SessionId {
    connect(daemon)
        .create(NewSession {
            filing: Filing {
                title: Title::try_from(title.to_owned()).unwrap(),
                group: PathBuf::from("/repo"),
                subject: Subject::Annotate {
                    path: PathBuf::from("/repo/doc.md"),
                },
            },
            snapshot: "# Doc\n".to_owned(),
        })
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
    let Event::Created { session } = receive_within_deadline(events).unwrap();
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
