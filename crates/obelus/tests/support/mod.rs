use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use obelus::client::Client;
use obelus_protocol::{Home, SessionSummary};
use obelusd::Daemon;
use tempfile::TempDir;
use tokio::runtime::Runtime;

pub struct TestDaemon {
    home: TempDir,
    _runtime: Runtime,
}

impl TestDaemon {
    pub fn start() -> Self {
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

    pub fn home(&self) -> &Path {
        self.home.path()
    }

    pub fn client(&self) -> Client {
        Client::connect(&Home::new(self.home()).socket()).unwrap()
    }

    pub fn list(&self) -> Vec<SessionSummary> {
        self.client().list().unwrap()
    }

    pub fn session_dir_names(&self) -> Vec<String> {
        fs::read_dir(self.home().join("sessions"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect()
    }
}

pub fn obelus(home: &Path, working_dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_obelus"))
        .args(args)
        .env("OBELUS_HOME", home)
        .current_dir(working_dir)
        .output()
        .unwrap()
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
    home: TempDir,
    connection: JoinHandle<()>,
}

impl ScriptedDaemon {
    pub fn replying_to_hello_with(reply: &'static str) -> Self {
        let home = tempfile::tempdir().unwrap();
        let listener = UnixListener::bind(Home::new(home.path()).socket()).unwrap();
        listener.set_nonblocking(true).unwrap();
        let connection = thread::spawn(move || {
            let stream = accept_within(&listener, SCRIPTED_ACCEPT_DEADLINE);
            stream.set_nonblocking(false).unwrap();
            let mut hello = String::new();
            BufReader::new(&stream).read_line(&mut hello).unwrap();
            writeln!(&stream, "{reply}").unwrap();
        });
        Self { home, connection }
    }

    pub fn home(&self) -> PathBuf {
        self.home.path().to_path_buf()
    }

    pub fn finish(self) {
        self.connection.join().unwrap();
    }
}
