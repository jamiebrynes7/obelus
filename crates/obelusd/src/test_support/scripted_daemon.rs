use std::any::Any;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use obelus_protocol::{ClientHello, DaemonHello, Home, PROTOCOL_VERSION, Request, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tempfile::TempDir;

const CLIENT_DEADLINE: Duration = Duration::from_secs(10);
const CONNECTION_POLL: Duration = Duration::from_millis(10);

pub struct ScriptedDaemon {
    root: TempDir,
    served: Arc<Served>,
    accepting: Option<JoinHandle<()>>,
}

#[derive(Default)]
struct Served {
    stopping: AtomicBool,
    connections: Mutex<Vec<JoinHandle<()>>>,
    failures: Mutex<Vec<String>>,
}

pub struct ScriptedConnection {
    reader: BufReader<UnixStream>,
    writer: UnixStream,
}

impl ScriptedDaemon {
    pub fn serve(script: impl Fn(ScriptedConnection) + Send + Sync + 'static) -> Self {
        let root = tempfile::tempdir().expect("create a temporary obelus home");
        let listener = UnixListener::bind(Home::new(root.path()).socket())
            .expect("bind the scripted daemon's socket");
        let served = Arc::new(Served::default());
        let accepting = Arc::clone(&served);
        let script = Arc::new(script);
        let accepting = thread::spawn(move || accepting.accept_until_stopped(&listener, &script));
        Self {
            root,
            served,
            accepting: Some(accepting),
        }
    }

    pub fn root(&self) -> &Path {
        self.root.path()
    }

    pub fn home(&self) -> Home {
        Home::new(self.root())
    }

    pub fn finish(mut self) {
        let give_up_at = Instant::now() + CLIENT_DEADLINE;
        while self.served.connections().is_empty() {
            assert!(
                Instant::now() < give_up_at,
                "no client ever connected to the scripted daemon"
            );
            thread::sleep(CONNECTION_POLL);
        }
        self.stop_accepting();
        let connections = std::mem::take(&mut *self.served.connections());
        for connection in connections {
            connection
                .join()
                .expect("a scripted connection's panic is caught and recorded");
        }
    }

    fn stop_accepting(&mut self) {
        let Some(accepting) = self.accepting.take() else {
            return;
        };
        self.served.stopping.store(true, Ordering::SeqCst);
        let _wake_the_accept_loop_unless_it_already_ended =
            UnixStream::connect(self.home().socket());
        accepting
            .join()
            .expect("the accept loop records its failures rather than panicking");
    }
}

impl Drop for ScriptedDaemon {
    fn drop(&mut self) {
        self.stop_accepting();
        if thread::panicking() {
            return;
        }
        let failures = self.served.failures();
        assert!(
            failures.is_empty(),
            "the scripted daemon failed:\n{}",
            failures.join("\n")
        );
    }
}

impl Served {
    fn accept_until_stopped(
        self: &Arc<Self>,
        listener: &UnixListener,
        script: &Arc<impl Fn(ScriptedConnection) + Send + Sync + 'static>,
    ) {
        for stream in listener.incoming() {
            if self.stopping.load(Ordering::SeqCst) {
                return;
            }
            match stream {
                Ok(stream) => self.run(stream, Arc::clone(script)),
                Err(error) => {
                    self.fail(format!("scripted daemon stopped accepting: {error}"));
                    return;
                }
            }
        }
    }

    fn run(
        self: &Arc<Self>,
        stream: UnixStream,
        script: Arc<impl Fn(ScriptedConnection) + Send + Sync + 'static>,
    ) {
        let served = Arc::clone(self);
        let connection = thread::spawn(move || {
            let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
                script(ScriptedConnection::new(stream));
            }));
            if let Err(panic) = outcome {
                served.fail(panic_message(panic.as_ref()));
            }
        });
        self.connections().push(connection);
    }

    fn fail(&self, failure: String) {
        self.failures().push(failure);
    }

    fn connections(&self) -> MutexGuard<'_, Vec<JoinHandle<()>>> {
        self.connections
            .lock()
            .expect("scripted daemon connections lock poisoned")
    }

    fn failures(&self) -> MutexGuard<'_, Vec<String>> {
        self.failures
            .lock()
            .expect("scripted daemon failures lock poisoned")
    }
}

fn panic_message(panic: &(dyn Any + Send)) -> String {
    if let Some(message) = panic.downcast_ref::<&str>() {
        return (*message).to_owned();
    }
    if let Some(message) = panic.downcast_ref::<String>() {
        return message.clone();
    }
    "a scripted connection panicked".to_owned()
}

impl ScriptedConnection {
    fn new(stream: UnixStream) -> Self {
        stream
            .set_read_timeout(Some(CLIENT_DEADLINE))
            .expect("bound how long the client may stay silent");
        let writer = stream
            .try_clone()
            .expect("clone the scripted connection's stream");
        Self {
            reader: BufReader::new(stream),
            writer,
        }
    }

    fn read_line(&mut self) -> String {
        let mut line = String::new();
        let read = self
            .reader
            .read_line(&mut line)
            .expect("read a line from the client");
        assert!(read > 0, "the client left before sending a line");
        line
    }

    fn send_line(&mut self, line: &str) {
        writeln!(self.writer, "{line}").expect("send a line to the client");
    }

    fn receive<T: DeserializeOwned>(&mut self) -> T {
        let line = self.read_line();
        serde_json::from_str(&line).unwrap_or_else(|error| {
            panic!("the client sent {line:?}, not the expected message: {error}")
        })
    }

    pub fn send(&mut self, message: &impl Serialize) {
        let line = serde_json::to_string(message).expect("encode a message to the client");
        self.send_line(&line);
    }

    pub fn answer_hello(&mut self, hello: &DaemonHello) {
        let ClientHello::Hello { .. } = self.receive();
        self.send(hello);
    }

    pub fn greet(&mut self) {
        self.answer_hello(&DaemonHello::Hello {
            version: PROTOCOL_VERSION,
        });
    }

    pub fn next_request(&mut self) -> Request {
        self.receive()
    }

    pub fn reply(&mut self, response: &Response) {
        self.send(response);
    }

    pub fn wait_for_the_client_to_leave(&mut self) {
        let mut rest = Vec::new();
        match self.reader.read_to_end(&mut rest) {
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::ConnectionReset => {}
            Err(error) => panic!("the client never left: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Client {
        reader: BufReader<UnixStream>,
        writer: UnixStream,
    }

    impl Client {
        fn saying_hello(daemon: &ScriptedDaemon) -> Self {
            let stream = UnixStream::connect(daemon.home().socket())
                .expect("connect to the scripted daemon");
            let mut client = Self {
                reader: BufReader::new(stream.try_clone().expect("clone the client's stream")),
                writer: stream,
            };
            client.send_line(&format!(
                r#"{{"type":"hello","version":{PROTOCOL_VERSION}}}"#
            ));
            client.read_line();
            client
        }

        fn send_line(&mut self, line: &str) {
            writeln!(self.writer, "{line}").expect("send a line to the scripted daemon");
        }

        fn read_line(&mut self) -> String {
            let mut line = String::new();
            self.reader
                .read_line(&mut line)
                .expect("read a line from the scripted daemon");
            line
        }
    }

    #[test]
    #[should_panic(expected = "does not answer List")]
    fn a_script_panicking_on_its_connection_thread_fails_the_test() {
        let daemon = ScriptedDaemon::serve(|mut connection| {
            connection.greet();
            let request = connection.next_request();
            panic!("this script does not answer {request:?}");
        });
        let mut client = Client::saying_hello(&daemon);
        client.send_line(r#"{"type":"list"}"#);

        daemon.finish();
    }

    #[test]
    #[should_panic(expected = "the client sent")]
    fn a_message_the_script_did_not_expect_fails_the_test() {
        let daemon = ScriptedDaemon::serve(|mut connection| {
            connection.greet();
            connection.next_request();
        });
        let mut client = Client::saying_hello(&daemon);
        client.send_line("not a request");

        daemon.finish();
    }

    #[test]
    fn a_script_that_completes_finishes_cleanly() {
        let daemon = ScriptedDaemon::serve(|mut connection| {
            connection.greet();
            connection.next_request();
            connection.reply(&Response::Sessions { sessions: vec![] });
        });
        let mut client = Client::saying_hello(&daemon);
        client.send_line(r#"{"type":"list"}"#);

        let reply = client.read_line();

        assert_eq!(reply, "{\"type\":\"sessions\",\"sessions\":[]}\n");
        daemon.finish();
    }
}
