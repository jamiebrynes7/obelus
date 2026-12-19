use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use obelus_client::{Client, ConnectOptions};
use obelus_protocol::{DaemonHello, SessionSummary};
pub use obelusd::test_support::{ScriptedDaemon, TestDaemon};

pub const RELEASE_DEADLINE: Duration = Duration::from_secs(10);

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

pub fn daemon_answering_hello_with(hello: DaemonHello) -> ScriptedDaemon {
    ScriptedDaemon::serve(move |mut connection| connection.answer_hello(&hello))
}

pub fn daemon_never_replying() -> ScriptedDaemon {
    ScriptedDaemon::serve(|mut connection| connection.wait_for_the_client_to_leave())
}

pub fn daemon_silent_after_the_handshake() -> ScriptedDaemon {
    ScriptedDaemon::serve(|mut connection| {
        connection.greet();
        connection.wait_for_the_client_to_leave();
    })
}

pub fn output_within(mut waiting: Child, deadline: Duration) -> Output {
    let give_up_at = Instant::now() + deadline;
    while waiting.try_wait().unwrap().is_none() {
        if Instant::now() >= give_up_at {
            waiting.kill().unwrap();
            panic!("wait did not exit within {deadline:?}");
        }
        thread::sleep(Duration::from_millis(20));
    }
    waiting.wait_with_output().unwrap()
}
