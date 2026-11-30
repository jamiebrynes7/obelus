use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use obelus_client::Client;
use obelus_protocol::{Home, SessionSummary};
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
        Client::connect(&self.home().socket()).unwrap()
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

pub struct ScriptedDaemon {
    root: TempDir,
    connection: JoinHandle<()>,
}

impl ScriptedDaemon {
    pub fn replying_to_hello_with(reply: &'static str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let listener = UnixListener::bind(Home::new(root.path()).socket()).unwrap();
        listener.set_nonblocking(true).unwrap();
        let connection = thread::spawn(move || {
            let stream = accept_within(&listener, SCRIPTED_ACCEPT_DEADLINE);
            stream.set_nonblocking(false).unwrap();
            let mut hello = String::new();
            BufReader::new(&stream).read_line(&mut hello).unwrap();
            writeln!(&stream, "{reply}").unwrap();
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
