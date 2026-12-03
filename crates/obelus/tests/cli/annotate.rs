use std::fs;
use std::process::Command;

use obelus_protocol::{
    DaemonHello, Home, MAX_REQUEST_BYTES, PROTOCOL_VERSION, SessionId, Subject, VersionMismatch,
};

use crate::support::{
    TestDaemon, TestDaemonExt, daemon_answering_hello_with, obelus, obelus_without_a_home, stderr,
};

const DOC: &str = "# Design\n\nSome prose.\n";

fn workdir_with_doc() -> tempfile::TempDir {
    let workdir = tempfile::tempdir().unwrap();
    fs::write(workdir.path().join("doc.md"), DOC).unwrap();
    workdir
}

fn only_filed_id(daemon: &TestDaemon) -> SessionId {
    let [summary] = daemon.list().try_into().unwrap();
    summary.metadata.id
}

#[test]
fn files_the_document_and_prints_its_id() {
    let daemon = TestDaemon::start();
    let workdir = workdir_with_doc();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["annotate", "--title", "Design review", "doc.md"],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let id = only_filed_id(&daemon);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("{{\"id\":\"{}\"}}\n", id.as_str())
    );
    let workdir = fs::canonicalize(workdir.path()).unwrap();
    let expected_path = workdir.join("doc.md");

    let session_dir = daemon.session_dir(&id);
    let stored = daemon.stored_session_metadata(&id);
    assert_eq!(stored.id, id);
    assert_eq!(stored.filing.title.as_str(), "Design review");
    assert_eq!(stored.filing.group, workdir);
    assert_eq!(
        stored.filing.subject,
        Subject::Annotate {
            path: expected_path
        }
    );
    assert_eq!(
        fs::read_to_string(session_dir.join("content.md")).unwrap(),
        DOC
    );

    let listed: Vec<_> = daemon
        .list()
        .into_iter()
        .map(|summary| summary.metadata)
        .collect();
    assert_eq!(listed, [stored]);
    assert_eq!(daemon.client().get(id).unwrap().snapshot, DOC);
}

#[test]
fn groups_by_the_git_toplevel_of_the_working_directory() {
    let daemon = TestDaemon::start();
    let repo = tempfile::tempdir().unwrap();
    let git_init = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(repo.path())
        .status()
        .unwrap();
    assert!(git_init.success());
    let nested = repo.path().join("docs/specs");
    fs::create_dir_all(&nested).unwrap();
    fs::write(nested.join("doc.md"), DOC).unwrap();

    let output = obelus(
        daemon.root(),
        &nested,
        &["annotate", "--title", "Spec", "doc.md"],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let [summary] = daemon.list().try_into().unwrap();
    assert_eq!(
        summary.metadata.filing.group,
        fs::canonicalize(repo.path()).unwrap()
    );
}

#[test]
fn a_missing_file_exits_1_and_files_nothing() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["annotate", "--title", "Spec", "missing.md"],
    );

    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("missing.md"),
        "{}",
        stderr(&output)
    );
    assert!(output.stdout.is_empty());
    assert_eq!(daemon.list(), []);
    assert!(daemon.session_dir_names().is_empty());
}

#[test]
fn an_empty_or_blank_title_exits_1_and_files_nothing() {
    let daemon = TestDaemon::start();
    let workdir = workdir_with_doc();

    for title in ["", "   "] {
        let output = obelus(
            daemon.root(),
            workdir.path(),
            &["annotate", "--title", title, "doc.md"],
        );

        assert_eq!(output.status.code(), Some(1), "title {title:?}");
        assert!(stderr(&output).contains("--title"), "{}", stderr(&output));
    }
    assert_eq!(daemon.list(), []);
    assert!(daemon.session_dir_names().is_empty());
}

#[test]
fn a_description_file_is_for_reviews_only() {
    let daemon = TestDaemon::start();
    let workdir = workdir_with_doc();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &[
            "annotate",
            "--title",
            "Spec",
            "--description-file",
            "doc.md",
            "doc.md",
        ],
    );

    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("--description-file"),
        "{}",
        stderr(&output)
    );
    assert_eq!(daemon.list(), []);
}

#[test]
fn an_absent_title_exits_1_and_files_nothing() {
    let daemon = TestDaemon::start();
    let workdir = workdir_with_doc();

    let output = obelus(daemon.root(), workdir.path(), &["annotate", "doc.md"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--title"), "{}", stderr(&output));
    assert_eq!(daemon.list(), []);
}

#[test]
fn an_unreachable_daemon_exits_2_naming_the_socket() {
    let root = tempfile::tempdir().unwrap();
    let workdir = workdir_with_doc();

    let output = obelus(
        root.path(),
        workdir.path(),
        &["annotate", "--title", "Spec", "doc.md"],
    );

    assert_eq!(output.status.code(), Some(2));
    let socket = Home::new(root.path()).socket();
    let message = stderr(&output);
    assert!(message.contains("obelusd is not running"), "{message}");
    assert!(message.contains(&socket.display().to_string()), "{message}");
}

#[test]
fn a_daemon_rejecting_our_version_exits_2_naming_both_versions() {
    let daemon = daemon_answering_hello_with(DaemonHello::VersionMismatch(VersionMismatch {
        client: PROTOCOL_VERSION,
        daemon: 999,
    }));
    let workdir = workdir_with_doc();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["annotate", "--title", "Spec", "doc.md"],
    );
    daemon.finish();

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains(&format!(
            "protocol version mismatch: client {PROTOCOL_VERSION}, daemon 999"
        )),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_daemon_answering_with_another_version_exits_2_naming_both() {
    let daemon = daemon_answering_hello_with(DaemonHello::Hello { version: 999 });
    let workdir = workdir_with_doc();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["annotate", "--title", "Spec", "doc.md"],
    );
    daemon.finish();

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains(&format!(
            "protocol version mismatch: client {PROTOCOL_VERSION}, daemon 999"
        )),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_document_over_the_request_limit_exits_1_and_files_nothing() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();
    fs::write(
        workdir.path().join("huge.md"),
        "a".repeat(MAX_REQUEST_BYTES),
    )
    .unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["annotate", "--title", "Huge", "huge.md"],
    );

    assert_eq!(output.status.code(), Some(1));
    let message = stderr(&output);
    assert!(
        message.contains(&format!("exceeds the {MAX_REQUEST_BYTES} byte limit")),
        "{message}"
    );
    assert_eq!(daemon.list(), []);
    assert!(daemon.session_dir_names().is_empty());
}

#[test]
fn filing_with_no_obelus_home_to_find_the_daemon_is_a_usage_error() {
    let workdir = workdir_with_doc();

    let output = obelus_without_a_home(
        workdir.path(),
        &["annotate", "--title", "Design review", "doc.md"],
    );

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("cannot locate the obelus home"),
        "{}",
        stderr(&output)
    );
}
