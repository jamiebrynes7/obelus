use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use obelus_protocol::test_support::{
    annotate_session, png_header, review_decision, review_session,
};
use obelus_protocol::{
    AttachmentData, AttachmentDeclaration, AttachmentKind, NewSession, Ruling, SessionId,
};
use serde_json::{Value, json};

use crate::support::{
    ScriptedDaemon, TestDaemon, TestDaemonExt, daemon_never_replying,
    daemon_silent_after_the_handshake, obelus, obelus_without_a_home, stderr,
};

const LONGER_THAN_A_POLL: Duration = Duration::from_millis(1500);
const SOONER_THAN_A_POLL: Duration = Duration::from_millis(900);
const RELEASE_DEADLINE: Duration = Duration::from_secs(10);
const SOONER_THAN_THE_POLL_REPLY_CEILING: Duration = Duration::from_secs(4);
const SHORTER_THAN_THE_RESTART_GRACE: Duration = Duration::from_secs(2);
const LONGER_THAN_THE_RESTART_GRACE: Duration = Duration::from_secs(9);
const DECIDED_AT: &str = "2027-03-04T05:06:07Z";

fn file(daemon: &TestDaemon) -> SessionId {
    daemon
        .client()
        .create(review_session("Diff", "/repo"))
        .unwrap()
}

fn decide(daemon: &TestDaemon, id: &SessionId) {
    daemon.clock().set(DECIDED_AT.parse().unwrap());
    daemon
        .client()
        .decide(id.clone(), review_decision(DECIDED_AT).ruling)
        .unwrap();
}

fn decision_json(id: &SessionId) -> Value {
    json!({
        "id": id.as_str(),
        "decision": "changes_requested",
        "decided_at": DECIDED_AT,
        "comment": "close, but not yet",
        "annotations": [{
            "old": {"file": "src/lib.rs", "lines": [10, 11]},
            "new": {"file": "src/lib.rs", "lines": [12, 18]},
            "quote": "fn main() {}",
            "comment": "what to change",
        }],
    })
}

fn stdout_json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap()
}

fn timed_wait(daemon: &TestDaemon, args: &[&str]) -> (Output, Duration) {
    let workdir = tempfile::tempdir().unwrap();
    let mut wait_args = vec!["wait"];
    wait_args.extend_from_slice(args);
    let started = Instant::now();
    let output = obelus(daemon.root(), workdir.path(), &wait_args);
    (output, started.elapsed())
}

fn released_by_a_decision(daemon: &TestDaemon, args: &[&str]) {
    released_by_a_decision_on(daemon, &file(daemon), args);
}

fn released_by_a_decision_on(daemon: &TestDaemon, id: &SessionId, args: &[&str]) {
    let mut waiting = spawn_wait(daemon, id, args);
    thread::sleep(LONGER_THAN_A_POLL);
    assert!(
        waiting.try_wait().unwrap().is_none(),
        "wait returned before a decision"
    );

    decide(daemon, id);
    let output = output_within(waiting, RELEASE_DEADLINE);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout_json(&output), decision_json(id));
}

fn output_within(mut waiting: Child, deadline: Duration) -> Output {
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

fn spawn_wait(daemon: &TestDaemon, id: &SessionId, args: &[&str]) -> Child {
    Command::new(env!("CARGO_BIN_EXE_obelus"))
        .arg("wait")
        .arg(id.as_str())
        .args(args)
        .env("OBELUS_HOME", daemon.root())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

#[test]
fn a_blocked_wait_is_released_by_a_decision_and_prints_it() {
    released_by_a_decision(&TestDaemon::start(), &[]);
}

#[test]
fn a_decision_that_arrives_before_the_timeout_releases_the_wait() {
    released_by_a_decision(&TestDaemon::start(), &["--timeout", "30s"]);
}

#[test]
fn waiting_on_a_decided_session_returns_the_same_decision_at_once_every_time() {
    let daemon = TestDaemon::start();
    let id = file(&daemon);
    decide(&daemon, &id);

    let runs = [
        timed_wait(&daemon, &[id.as_str()]),
        timed_wait(&daemon, &[id.as_str()]),
    ];

    for (output, elapsed) in runs {
        assert!(output.status.success(), "{}", stderr(&output));
        assert_eq!(stdout_json(&output), decision_json(&id));
        assert!(elapsed < SOONER_THAN_A_POLL, "took {elapsed:?}");
    }
}

#[test]
fn a_zero_timeout_asks_once_and_reports_pending() {
    let daemon = TestDaemon::start();
    let id = file(&daemon);

    let (output, elapsed) = timed_wait(&daemon, &[id.as_str(), "--timeout", "0"]);

    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert_eq!(
        stdout_json(&output),
        json!({"id": id.as_str(), "status": "pending"})
    );
    assert!(elapsed < SOONER_THAN_A_POLL, "took {elapsed:?}");
}

#[test]
fn a_timeout_that_passes_first_reports_pending_after_it() {
    let daemon = TestDaemon::start();
    let id = file(&daemon);
    let timeout = Duration::from_millis(1200);

    let (output, elapsed) = timed_wait(&daemon, &[id.as_str(), "--timeout", "1200ms"]);

    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert_eq!(
        stdout_json(&output),
        json!({"id": id.as_str(), "status": "pending"})
    );
    assert!(elapsed >= timeout, "took {elapsed:?}");
}

#[test]
fn an_unknown_session_exits_two() {
    let daemon = TestDaemon::start();

    let (output, _) = timed_wait(&daemon, &["ob-zzzzzz"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        stderr(&output).contains("unknown session ob-zzzzzz"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_malformed_id_is_a_usage_error() {
    let daemon = TestDaemon::start();

    let (output, _) = timed_wait(&daemon, &["../etc"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("invalid session id"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn waiting_with_no_obelus_home_to_find_the_daemon_is_a_usage_error() {
    let daemon = TestDaemon::start();
    let id = file(&daemon);

    let output = obelus_without_a_home(daemon.root(), &["wait", id.as_str()]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("cannot locate the obelus home"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn waiting_with_no_daemon_running_exits_two() {
    let mut daemon = TestDaemon::start();
    let id = file(&daemon);
    daemon.stop();

    let (output, _) = timed_wait(&daemon, &[id.as_str()]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("obelusd is not running"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn pending_and_decided_sessions_survive_a_daemon_restart() {
    let mut daemon = TestDaemon::start();
    let pending = file(&daemon);
    let decided = file(&daemon);
    decide(&daemon, &decided);

    daemon.restart();

    let (output, elapsed) = timed_wait(&daemon, &[decided.as_str()]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout_json(&output), decision_json(&decided));
    assert!(elapsed < SOONER_THAN_A_POLL, "took {elapsed:?}");
    let (output, _) = timed_wait(&daemon, &[pending.as_str(), "--timeout", "0"]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert_eq!(
        stdout_json(&output),
        json!({"id": pending.as_str(), "status": "pending"})
    );
}

#[test]
fn a_wait_rides_out_a_daemon_restart_and_still_returns_the_decision() {
    let mut daemon = TestDaemon::start();
    let id = file(&daemon);
    let waiting = spawn_wait(&daemon, &id, &[]);
    thread::sleep(LONGER_THAN_A_POLL);

    daemon.stop();
    thread::sleep(SHORTER_THAN_THE_RESTART_GRACE);
    daemon.restart();
    decide(&daemon, &id);
    let output = output_within(waiting, RELEASE_DEADLINE);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout_json(&output), decision_json(&id));
}

#[test]
fn a_daemon_down_past_the_grace_exits_two_and_a_rerun_collects_the_decision() {
    let mut daemon = TestDaemon::start();
    let id = file(&daemon);
    let waiting = spawn_wait(&daemon, &id, &[]);
    thread::sleep(LONGER_THAN_A_POLL);

    daemon.stop();
    let started = Instant::now();
    let output = output_within(waiting, RELEASE_DEADLINE);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(output.stdout.is_empty());
    assert!(
        stderr(&output).contains("obelusd is not running"),
        "{}",
        stderr(&output)
    );
    let elapsed = started.elapsed();
    assert!(
        (SHORTER_THAN_THE_RESTART_GRACE..LONGER_THAN_THE_RESTART_GRACE).contains(&elapsed),
        "took {elapsed:?}"
    );
    daemon.restart();
    released_by_a_decision_on(&daemon, &id, &[]);
}

#[test]
fn the_restart_grace_never_extends_the_timeout() {
    let mut daemon = TestDaemon::start();
    let id = file(&daemon);
    daemon.stop();

    let (output, elapsed) = timed_wait(&daemon, &[id.as_str(), "--timeout", "500ms"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("obelusd is not running"),
        "{}",
        stderr(&output)
    );
    assert!(elapsed < SHORTER_THAN_THE_RESTART_GRACE, "took {elapsed:?}");
}

fn assert_exits_two_within_the_poll_floor(daemon: ScriptedDaemon) {
    let workdir = tempfile::tempdir().unwrap();

    let started = Instant::now();
    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["wait", "ob-aaaaaa", "--timeout", "0"],
    );
    let elapsed = started.elapsed();

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(output.stdout.is_empty());
    assert!(
        stderr(&output).contains("did not reply within"),
        "{}",
        stderr(&output)
    );
    assert!(
        elapsed < SOONER_THAN_THE_POLL_REPLY_CEILING,
        "took {elapsed:?}"
    );
    daemon.finish();
}

#[test]
fn a_zero_timeout_against_a_daemon_that_never_answers_the_handshake_exits_two_within_the_floor() {
    assert_exits_two_within_the_poll_floor(daemon_never_replying());
}

#[test]
fn a_zero_timeout_against_a_daemon_that_never_answers_the_decision_exits_two_within_the_floor() {
    assert_exits_two_within_the_poll_floor(daemon_silent_after_the_handshake());
}

#[test]
fn a_decision_on_a_region_of_an_image_prints_the_image_and_its_pixel_region() {
    let daemon = TestDaemon::start();
    let mut client = daemon.client();
    let id = client
        .create(NewSession {
            attachments: vec![AttachmentDeclaration {
                name: "shots/queue.png".to_owned(),
                kind: AttachmentKind::Image,
            }],
            ..annotate_session("Doc", "/repo")
        })
        .unwrap();
    client
        .attach(
            id.clone(),
            "shots/queue.png".to_owned(),
            AttachmentData::new(png_header(640, 480)),
        )
        .unwrap();
    client.commit(id.clone()).unwrap();
    let annotation = json!({
        "file": "/repo/doc.md",
        "lines": [12, 12],
        "image": "shots/queue.png",
        "region": [40, 120, 300, 80],
        "quote": "![queue](shots/queue.png)",
        "comment": "this row's spacing is off",
    });
    let ruling: Ruling = serde_json::from_value(json!({
        "decision": "changes_requested",
        "annotations": [annotation.clone()],
    }))
    .unwrap();
    daemon.clock().set(DECIDED_AT.parse().unwrap());
    client.decide(id.clone(), ruling).unwrap();

    let (output, _) = timed_wait(&daemon, &[id.as_str()]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout_json(&output),
        json!({
            "id": id.as_str(),
            "decision": "changes_requested",
            "decided_at": DECIDED_AT,
            "annotations": [annotation],
        })
    );
}
