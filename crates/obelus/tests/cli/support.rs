use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use obelus_client::{Client, ConnectOptions};
use obelus_protocol::{DaemonHello, Home, PROTOCOL_VERSION, SessionSummary};
pub use obelusd::test_support::TestDaemon;
use tempfile::TempDir;

pub trait TestDaemonExt {
    fn client(&self) -> Client;

    fn list(&self) -> Vec<SessionSummary> {
        self.client().list().unwrap()
    }
}

impl TestDaemonExt for TestDaemon {
    fn client(&self) -> Client {
        Client::connect_with_options(ConnectOptions::default().socket(self.home().socket()))
            .unwrap()
    }
}

pub fn obelus(root: &Path, working_dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_obelus"))
        .args(args)
        .env("OBELUS_HOME", root)
        .current_dir(working_dir)
        .output()
        .unwrap()
}

pub fn obelus_without_a_home(working_dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_obelus"))
        .args(args)
        .env_remove("OBELUS_HOME")
        .env_remove("HOME")
        .current_dir(working_dir)
        .output()
        .unwrap()
}

pub fn obelus_with_stdin(root: &Path, working_dir: &Path, args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_obelus"))
        .args(args)
        .env("OBELUS_HOME", root)
        .current_dir(working_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

const SCRIPTED_ACCEPT_DEADLINE: Duration = Duration::from_secs(10);
const SCRIPTED_ACCEPT_POLL: Duration = Duration::from_millis(10);

fn accept_within(listener: &UnixListener, deadline: Duration) -> UnixStream {
    let give_up_at = Instant::now() + deadline;
    loop {
        match listener.accept() {
            Ok((stream, _)) => return stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    Instant::now() < give_up_at,
                    "obelus never connected to the scripted daemon"
                );
                thread::sleep(SCRIPTED_ACCEPT_POLL);
            }
            Err(error) => panic!("scripted daemon failed to accept: {error}"),
        }
    }
}

fn read_one_line(stream: &UnixStream) {
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
}

fn hold_open_until_the_client_leaves(mut stream: &UnixStream) {
    let mut drained = Vec::new();
    let _client_left = stream.read_to_end(&mut drained);
}

pub struct ScriptedDaemon {
    root: TempDir,
    connection: JoinHandle<()>,
}

impl ScriptedDaemon {
    pub fn replying_to_hello_with(reply: impl Into<String>) -> Self {
        let reply = reply.into();
        Self::scripted(move |stream| {
            read_one_line(&stream);
            writeln!(&stream, "{reply}").unwrap();
        })
    }

    pub fn never_replying() -> Self {
        Self::scripted(|stream| hold_open_until_the_client_leaves(&stream))
    }

    pub fn silent_after_the_handshake() -> Self {
        Self::scripted(|stream| {
            read_one_line(&stream);
            let hello = DaemonHello::Hello {
                version: PROTOCOL_VERSION,
            };
            writeln!(&stream, "{}", serde_json::to_string(&hello).unwrap()).unwrap();
            hold_open_until_the_client_leaves(&stream);
        })
    }

    fn scripted(script: impl FnOnce(UnixStream) + Send + 'static) -> Self {
        let root = tempfile::tempdir().unwrap();
        let listener = UnixListener::bind(Home::new(root.path()).socket()).unwrap();
        listener.set_nonblocking(true).unwrap();
        let connection = thread::spawn(move || {
            let stream = accept_within(&listener, SCRIPTED_ACCEPT_DEADLINE);
            stream.set_nonblocking(false).unwrap();
            script(stream);
        });
        Self { root, connection }
    }

    pub fn root(&self) -> &Path {
        self.root.path()
    }

    pub fn finish(self) {
        self.connection.join().unwrap();
    }
}
