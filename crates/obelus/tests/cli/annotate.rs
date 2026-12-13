use std::fs;
use std::process::Command;

use obelus_protocol::test_support::{gif_header, image_details, png_header};
use obelus_protocol::{
    Attachment, AttachmentKind, DaemonHello, Home, MAX_REQUEST_BYTES, PROTOCOL_VERSION, SessionId,
    Subject, VersionMismatch,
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
fn groups_by_the_repository_checkout_of_the_working_directory() {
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

fn image(name: &str, width: u32, height: u32) -> Attachment {
    Attachment {
        name: name.to_owned(),
        details: image_details(width, height),
    }
}

#[test]
fn files_a_doc_with_its_local_images_as_attachments() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    fs::create_dir(workdir.path().join("shots")).unwrap();
    fs::write(workdir.path().join("shots/queue.png"), png_header(640, 480)).unwrap();
    fs::write(workdir.path().join("my shot.gif"), gif_header(3, 2)).unwrap();
    let absolute = elsewhere.path().join("abs.png");
    fs::write(&absolute, png_header(10, 20)).unwrap();
    let doc = format!(
        "# Doc\n\n![queue](shots/queue.png)\n\n![again](shots/queue.png)\n\n\
         ![spaced](my%20shot.gif)\n\n![absolute][abs]\n\n\
         ![raw](shots/queue.png?raw=true)\n\n![dark](my%20shot.gif#gh-dark-mode-only)\n\n\
         ![remote](https://example.com/r.png)\n\n![protocol-relative](//example.com/p.png)\n\n\
         [abs]: {}\n",
        absolute.display()
    );
    fs::write(workdir.path().join("doc.md"), &doc).unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["annotate", "--title", "Doc", "doc.md"],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let id = only_filed_id(&daemon);
    let mut client = daemon.client();
    let session = client.get(id.clone()).unwrap();
    assert_eq!(session.snapshot, doc);
    let absolute_name = absolute.display().to_string();
    let mut expected = vec![
        image(&absolute_name, 10, 20),
        image("my%20shot.gif", 3, 2),
        image("my%20shot.gif#gh-dark-mode-only", 3, 2),
        image("shots/queue.png", 640, 480),
        image("shots/queue.png?raw=true", 640, 480),
    ];
    expected.sort_by(|a, b| a.name.cmp(&b.name));
    assert_eq!(session.attachments, expected);
    let (kind, data) = client.attachment(id, "my%20shot.gif".to_owned()).unwrap();
    assert_eq!(kind, AttachmentKind::Image);
    assert_eq!(data.into_bytes(), gif_header(3, 2));
}

#[test]
fn a_doc_with_only_remote_images_is_filed_without_attachments() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();
    fs::write(
        workdir.path().join("doc.md"),
        "![a](https://example.com/a.png) ![b](data:image/png;base64,AAAA)\n",
    )
    .unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["annotate", "--title", "Doc", "doc.md"],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let id = only_filed_id(&daemon);
    assert_eq!(daemon.client().get(id).unwrap().attachments, []);
}

#[test]
fn unusable_local_images_exit_1_listing_every_one_and_file_nothing() {
    let daemon = TestDaemon::start();
    let workdir = tempfile::tempdir().unwrap();
    fs::write(workdir.path().join("good.png"), png_header(1, 1)).unwrap();
    fs::write(
        workdir.path().join("vector.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg"/>"#,
    )
    .unwrap();
    fs::write(workdir.path().join("flat.png"), png_header(0, 480)).unwrap();
    fs::create_dir(workdir.path().join("folder.png")).unwrap();
    let mut huge = png_header(1, 1);
    huge.resize(MAX_REQUEST_BYTES / 4 * 3 + 1, 0);
    fs::write(workdir.path().join("huge.png"), huge).unwrap();
    fs::write(
        workdir.path().join("doc.md"),
        "![ok](good.png) ![gone](missing.png) ![svg](vector.svg) ![flat](flat.png) ![dir](folder.png) ![big](huge.png) ![empty]() ![query only](?raw=true)\n",
    )
    .unwrap();

    let output = obelus(
        daemon.root(),
        workdir.path(),
        &["annotate", "--title", "Doc", "doc.md"],
    );

    assert_eq!(output.status.code(), Some(1));
    let message = stderr(&output);
    assert!(
        message.contains("cannot file doc.md: 7 of its local images cannot be attached"),
        "{message}"
    );
    for expected in [
        "missing.png: missing",
        "vector.svg: unsupported format",
        "flat.png: image without area: 0x480 pixels",
        "folder.png: unreadable",
        "huge.png: too large",
        "\"\": empty image path",
        "\"?raw=true\": empty image path",
    ] {
        assert!(message.contains(expected), "{expected}: {message}");
    }
    assert!(!message.contains("good.png"), "{message}");
    assert!(output.stdout.is_empty());
    assert_eq!(daemon.list(), []);
    assert!(daemon.session_dir_names().is_empty());
}
