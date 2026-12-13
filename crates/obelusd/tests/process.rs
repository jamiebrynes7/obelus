use std::io::{BufRead, BufReader};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use obelusd::test_support::TestDaemon;

const EXIT_DEADLINE: Duration = Duration::from_secs(10);
const LISTEN_DEADLINE: Duration = Duration::from_secs(10);

#[test]
fn obelusd_exits_successfully_when_another_instance_holds_the_home() {
    let daemon = TestDaemon::start();

    let output = run_obelusd_until_exit(
        Command::new(env!("CARGO_BIN_EXE_obelusd"))
            .env("OBELUS_HOME", daemon.home().root())
            .env("OBELUS_LOG", "info"),
    );

    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("already running"),
        "{output:?}"
    );
    assert!(daemon.home().socket().exists());
}

#[test]
fn obelusd_logs_listening_once_it_serves_a_fresh_home() {
    let home = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_obelusd"))
        .env("OBELUS_HOME", home.path())
        .env("OBELUS_LOG", "info")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stderr = BufReader::new(child.stderr.take().unwrap());
    let (line_sender, lines) = mpsc::channel();
    thread::spawn(move || {
        for line in stderr.lines().map_while(Result::ok) {
            if line_sender.send(line).is_err() {
                return;
            }
        }
    });

    let deadline = Instant::now() + LISTEN_DEADLINE;
    let mut seen = Vec::new();
    let listened = loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match lines.recv_timeout(remaining) {
            Ok(line) if line.contains("listening socket=") => break true,
            Ok(line) => seen.push(line),
            Err(_) => break false,
        }
    };
    child.kill().unwrap();
    child.wait().unwrap();

    assert!(listened, "obelusd never logged listening: {seen:#?}");
}

#[test]
fn obelusd_exits_with_a_failure_when_it_has_no_home() {
    let output = run_obelusd_until_exit(
        Command::new(env!("CARGO_BIN_EXE_obelusd"))
            .env_remove("OBELUS_HOME")
            .env_remove("HOME")
            .env("OBELUS_LOG", "info"),
    );

    assert!(!output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("cannot start obelusd"),
        "{output:?}"
    );
}

fn run_obelusd_until_exit(command: &mut Command) -> Output {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed() > EXIT_DEADLINE {
            child.kill().unwrap();
            panic!(
                "obelusd still running after {EXIT_DEADLINE:?}: {:?}",
                child.wait_with_output()
            );
        }
        thread::sleep(Duration::from_millis(20));
    }
    child.wait_with_output().unwrap()
}
