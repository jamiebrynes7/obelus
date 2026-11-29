use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

use obelus_protocol::{
    DaemonHello, Home, MAX_REQUEST_BYTES, PROTOCOL_VERSION, Response, VersionMismatch,
};
use obelusd::{Daemon, StartError};
use serde::de::DeserializeOwned;
use tempfile::TempDir;
use tokio::runtime::Runtime;

const REPLY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

struct RunningDaemon {
    home: TempDir,
    _runtime: Runtime,
}

impl RunningDaemon {
    fn start() -> Self {
        let home = tempfile::tempdir().unwrap();
        let runtime = Runtime::new().unwrap();
        let daemon = {
            let _context = runtime.enter();
            Daemon::start(&Home::new(home.path())).unwrap()
        };
        runtime.spawn(daemon.serve());
        Self {
            home,
            _runtime: runtime,
        }
    }

    fn connect(&self) -> RawConnection {
        let stream = UnixStream::connect(Home::new(self.home.path()).socket()).unwrap();
        stream.set_read_timeout(Some(REPLY_TIMEOUT)).unwrap();
        RawConnection {
            reader: BufReader::new(stream.try_clone().unwrap()),
            writer: stream,
        }
    }
}

struct RawConnection {
    reader: BufReader<UnixStream>,
    writer: UnixStream,
}

impl RawConnection {
    fn exchange<T: DeserializeOwned>(&mut self, line: &str) -> T {
        writeln!(self.writer, "{line}").unwrap();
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

    fn send_bytes(&mut self, bytes: &[u8]) -> Response {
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

fn error_message(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

#[test]
fn hello_with_the_current_version_is_answered_with_it() {
    let daemon = RunningDaemon::start();

    daemon.connect().handshake();
}

#[test]
fn mismatched_version_is_rejected_naming_both_versions_and_closed() {
    let daemon = RunningDaemon::start();
    let mut connection = daemon.connect();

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
    let daemon = RunningDaemon::start();
    let mut connection = daemon.connect();

    let reply: DaemonHello = connection.exchange(&"a".repeat(4096));

    assert!(
        matches!(&reply, DaemonHello::Error { message } if message.starts_with("hello exceeds")),
        "{reply:?}"
    );
    assert!(connection.is_closed());
}

#[test]
fn a_request_before_hello_is_rejected_and_closed() {
    let daemon = RunningDaemon::start();
    let mut connection = daemon.connect();

    let reply: DaemonHello = connection.exchange(r#"{"type":"list"}"#);

    assert!(
        matches!(&reply, DaemonHello::Error { message } if message.starts_with("expected hello")),
        "{reply:?}"
    );
    assert!(connection.is_closed());
}

#[test]
fn get_of_an_unknown_session_is_an_error() {
    let daemon = RunningDaemon::start();
    let mut connection = daemon.connect();
    connection.handshake();

    let message = error_message(connection.exchange(r#"{"type":"get","id":"ob-zzzzzz"}"#));

    assert_eq!(message, "unknown session ob-zzzzzz");
}

#[test]
fn a_malformed_request_is_answered_and_the_connection_stays_usable() {
    let daemon = RunningDaemon::start();
    let mut connection = daemon.connect();
    connection.handshake();

    let message = error_message(connection.exchange(r#"{"type":"get","id":"../../etc"}"#));
    let list: Response = connection.exchange(r#"{"type":"list"}"#);

    assert!(message.starts_with("malformed request"), "{message}");
    assert_eq!(list, Response::Sessions { sessions: vec![] });
}

#[test]
fn a_request_over_the_size_limit_is_rejected_and_closed() {
    let daemon = RunningDaemon::start();
    let mut connection = daemon.connect();
    connection.handshake();

    let message = error_message(connection.send_bytes(&vec![b'a'; MAX_REQUEST_BYTES + 1]));

    assert_eq!(
        message,
        format!("request exceeds the {MAX_REQUEST_BYTES} byte limit")
    );
    assert!(connection.is_closed());
}

#[test]
fn a_non_utf8_request_is_answered_and_the_connection_stays_usable() {
    let daemon = RunningDaemon::start();
    let mut connection = daemon.connect();
    connection.handshake();

    let message = error_message(connection.send_bytes(b"\xff\xfe\n"));
    let list: Response = connection.exchange(r#"{"type":"list"}"#);

    assert_eq!(message, "malformed request: message is not valid UTF-8");
    assert_eq!(list, Response::Sessions { sessions: vec![] });
}

#[test]
fn a_second_daemon_on_the_same_home_refuses_to_start() {
    let daemon = RunningDaemon::start();
    let runtime = Runtime::new().unwrap();
    let _context = runtime.enter();

    let second = Daemon::start(&Home::new(daemon.home.path()));

    assert!(matches!(second, Err(StartError::AlreadyRunning { .. })));
    daemon.connect().handshake();
}

#[test]
fn a_stale_socket_from_a_dead_daemon_is_replaced() {
    let home = tempfile::tempdir().unwrap();
    let socket = Home::new(home.path()).socket();
    drop(std::os::unix::net::UnixListener::bind(&socket).unwrap());
    assert!(socket.exists());
    let runtime = Runtime::new().unwrap();
    let _context = runtime.enter();

    assert!(Daemon::start(&Home::new(home.path())).is_ok());
}
