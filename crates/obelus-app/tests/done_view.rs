use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AnyWindowHandle, App, AppContext, ElementId, Role, TestAppContext, Window};
use obelus_app::Config;
use obelus_app::test_support::{
    choose_verdict, listed_titles, open_session_title, open_url_of, sidebar_statuses,
};
use obelus_client::{Client, ConnectOptions};
use obelus_protocol::test_support::{annotate_filing, annotate_session, file_lines, review_filing};
use obelus_protocol::{
    Anchor, Annotation, DiffLines, FileSpan, Home, NewSession, Ruling, SessionId, Verdict,
};
use obelusd::test_support::TestDaemon;

const SOCKET_PATCH: &str = include_str!("fixtures/socket.patch");
const LONG_FILE_PATCH: &str = include_str!("fixtures/long-file.patch");
const WIDE_CONTEXT_PATCH: &str = include_str!("fixtures/wide-context.patch");
const PLAN: &str = "# Plan\n\nShip the queue first.\n\n- then the diff\n";
const RECONNECT_INTERVAL: Duration = Duration::from_millis(20);
const UI_DEADLINE: Duration = Duration::from_secs(10);
const UI_POLL: Duration = Duration::from_millis(10);

fn client(daemon: &TestDaemon) -> Client {
    Client::connect_with_options(ConnectOptions::default().socket(daemon.home().socket())).unwrap()
}

fn file(daemon: &TestDaemon, session: NewSession) -> SessionId {
    client(daemon).create(session).unwrap()
}

fn decide(daemon: &TestDaemon, id: &SessionId, ruling: Ruling) {
    client(daemon).decide(id.clone(), ruling).unwrap();
}

fn start_app(home: Home, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.executor().allow_parking();
    let config = Config {
        home,
        user_home: None,
        reconnect_interval: RECONNECT_INTERVAL,
    };
    cx.update(|cx| obelus_app::start(&config, cx)).unwrap()
}

fn wait_until(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    what: &str,
    mut condition: impl FnMut(&mut Window, &mut App) -> bool,
) {
    let give_up_at = Instant::now() + UI_DEADLINE;
    loop {
        cx.run_until_parked();
        let met = cx
            .update_window(window, |_, window, cx| {
                window.render_frame(cx);
                condition(window, cx)
            })
            .unwrap();
        if met {
            return;
        }
        assert!(
            Instant::now() < give_up_at,
            "timed out waiting until {what}"
        );
        thread::sleep(UI_POLL);
    }
}

fn act(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    action: impl FnOnce(&mut Window, &mut App),
) {
    cx.update_window(window, |_, window, cx| action(window, cx))
        .unwrap();
}

fn shown(window: &Window, id: &'static str) -> bool {
    window.try_find(id).is_some_and(|element| element.visible())
}

fn labelled(window: &Window, label: &str) -> bool {
    window
        .try_find_by_label(label)
        .is_some_and(|element| element.visible())
}

fn notes(window: &Window) -> Vec<String> {
    window
        .find_all_by_role(Role::Note)
        .into_iter()
        .filter(|note| note.visible())
        .map(|note| note.label().unwrap().to_owned())
        .collect()
}

fn click_row(cx: &mut TestAppContext, window: AnyWindowHandle, id: &SessionId) {
    act(cx, window, |window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    });
}

fn show_done(cx: &mut TestAppContext, window: AnyWindowHandle) {
    act(cx, window, |window, cx| window.click("show-done", cx));
}

fn back_to_pending(cx: &mut TestAppContext, window: AnyWindowHandle) {
    act(cx, window, |window, cx| {
        assert_eq!(
            window.find("back-to-pending").label(),
            Some("Back to pending sessions")
        );
        window.click("back-to-pending", cx);
    });
}

fn approve(daemon: &TestDaemon, id: &SessionId) {
    decide(
        daemon,
        id,
        Ruling {
            verdict: Verdict::Approved,
            comment: None,
            annotations: Vec::new(),
        },
    );
}

fn annotation(anchor: Anchor, comment: &str) -> Annotation {
    Annotation {
        anchor,
        quote: String::new(),
        comment: comment.to_owned(),
    }
}

fn on_new(file: &str, first: u32, last: u32) -> Anchor {
    Anchor::Diff(DiffLines::New(file_lines(file, first, last)))
}

#[gpui_kit::test]
fn a_decided_doc_is_listed_under_done_and_opens_read_only_with_its_decision(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    file(&daemon, annotate_session("Waiting", "/repos/alpha"));
    let decided = file(
        &daemon,
        NewSession {
            filing: annotate_filing("Plan", "/repos/alpha"),
            snapshot: PLAN.to_owned(),
            description: None,
            attachments: Vec::new(),
        },
    );
    decide(
        &daemon,
        &decided,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: Some("Reorder the steps".to_owned()),
            annotations: vec![annotation(
                Anchor::File(file_lines("/repos/alpha/doc.md", 3, 3).into()),
                "Why first?",
            )],
        },
    );
    let window = start_app(daemon.home(), cx);
    wait_until(
        cx,
        window,
        "only the waiting session is listed, with Done offered below it",
        |window, _| listed_titles(window) == ["Waiting"] && shown(window, "show-done"),
    );

    show_done(cx, window);
    wait_until(
        cx,
        window,
        "only the decided session is listed",
        |window, _| listed_titles(window) == ["Plan"],
    );
    click_row(cx, window, &decided);

    wait_until(
        cx,
        window,
        "the doc is shown with its decision, comment and annotation",
        |window, _| {
            labelled(window, "Changes requested")
                && labelled(window, "Reorder the steps")
                && notes(window) == ["Why first?"]
        },
    );
    act(cx, window, |window, _| {
        assert!(!shown(window, "decision-actions"));
        assert!(window.try_find("show-comments").is_none());
        let note = window.find_by_label("Why first?").bounds();
        let column = window.find("comments-column").bounds();
        assert!(column.left() < note.left() && note.right() <= column.right());
        assert_eq!(window.find("comments-column").label(), Some("Comments · 1"));
    });
}

const STEPS: &str = "| Step | Owner |\n| ---- | ----- |\n| Cut  | Ada   |\n";

#[gpui_kit::test]
fn a_decided_doc_says_which_table_cell_an_annotation_is_on_and_lists_an_unplaced_one_last_by_where_it_was(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let decided = file(
        &daemon,
        NewSession {
            filing: annotate_filing("Steps", "/repos/alpha"),
            snapshot: STEPS.to_owned(),
            description: None,
            attachments: Vec::new(),
        },
    );
    let on_ada =
        FileSpan::narrowed_to_columns(file_lines("/repos/alpha/doc.md", 3, 3), [10, 12]).unwrap();
    let on_no_cell =
        FileSpan::narrowed_to_columns(file_lines("/repos/alpha/doc.md", 3, 3), [1, 2]).unwrap();
    decide(
        &daemon,
        &decided,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: None,
            annotations: vec![
                annotation(Anchor::File(on_no_cell), "Lost its cell"),
                annotation(Anchor::File(on_ada), "Ada is away"),
            ],
        },
    );
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the decided session is offered", |window, _| {
        shown(window, "show-done")
    });
    show_done(cx, window);
    wait_until(cx, window, "the decided session is listed", |window, _| {
        listed_titles(window) == ["Steps"]
    });
    click_row(cx, window, &decided);

    wait_until(
        cx,
        window,
        "each annotation says where it is",
        |window, _| {
            let mut locations: Vec<String> = window
                .find_all("annotation-location")
                .into_iter()
                .map(|location| location.label().unwrap().to_owned())
                .collect();
            locations.sort();
            let excerpts: Vec<String> = window
                .find_all("comment-excerpt")
                .into_iter()
                .map(|excerpt| excerpt.label().unwrap().to_owned())
                .collect();
            notes(window) == ["Ada is away", "Lost its cell"]
                && locations == ["Owner · row 1"]
                && excerpts == ["Ada", "/repos/alpha/doc.md · line 3, columns 1–2"]
        },
    );

    act(cx, window, |window, cx| {
        window
            .within(ElementId::NamedChild(
                std::sync::Arc::new(ElementId::from(("recorded-annotation", 0usize))),
                "listed".into(),
            ))
            .click("comment-excerpt", cx)
    });
    cx.run_until_parked();
    cx.update_window(window, |_, window, _| {
        assert!(
            window.try_find("pointed-out-block").is_none(),
            "an unplaced comment's excerpt points nothing out"
        )
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_decided_doc_without_annotations_opens_with_its_comments_collapsed_and_says_it_has_none(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let decided = file(&daemon, annotate_session("Plan", "/repos/alpha"));
    approve(&daemon, &decided);
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the decided session is offered", |window, _| {
        shown(window, "show-done")
    });
    show_done(cx, window);
    wait_until(cx, window, "the decided session is listed", |window, _| {
        listed_titles(window) == ["Plan"]
    });
    click_row(cx, window, &decided);
    wait_until(cx, window, "the comments are collapsed", |window, _| {
        shown(window, "show-comments")
    });
    act(cx, window, |window, cx| window.click("show-comments", cx));

    wait_until(cx, window, "the column says there are none", |window, _| {
        window
            .try_find("no-comments")
            .is_some_and(|hint| hint.label() == Some("No comments"))
    });
}

#[gpui_kit::test]
fn a_decided_diff_shows_its_annotations_inline_and_read_only(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let decided = file(
        &daemon,
        NewSession {
            filing: review_filing("Socket errors", "/repos/beta"),
            snapshot: SOCKET_PATCH.to_owned(),
            description: None,
            attachments: Vec::new(),
        },
    );
    decide(
        &daemon,
        &decided,
        Ruling {
            verdict: Verdict::Approved,
            comment: None,
            annotations: vec![
                annotation(on_new("src/socket.rs", 4, 5), "Nice"),
                annotation(
                    Anchor::Diff(DiffLines::OldAndNew {
                        old: file_lines("src/socket.rs", 4, 5),
                        new: file_lines("src/socket.rs", 4, 7),
                    }),
                    "Across",
                ),
                annotation(on_new("src/gone.rs", 1, 1), "Elsewhere"),
                annotation(on_new("src/socket.rs", 40, 42), "Past the hunk"),
                annotation(on_new("src/socket.rs", 10, 13), "Off the hunk's end"),
            ],
        },
    );
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "nothing to review is shown", |window, _| {
        shown(window, "nothing-to-review") && shown(window, "show-done")
    });
    show_done(cx, window);
    wait_until(cx, window, "Done lists the decided session", |window, _| {
        listed_titles(window) == ["Socket errors"]
    });

    click_row(cx, window, &decided);

    wait_until(
        cx,
        window,
        "the diff is shown with its decision and every annotation",
        |window, _| {
            labelled(window, "Approved")
                && labelled(window, "Diff for src/socket.rs")
                && notes(window).len() == 5
        },
    );
    act(cx, window, |window, _| {
        let mut notes = notes(window);
        notes.sort();
        assert_eq!(
            notes,
            [
                "Across",
                "Elsewhere",
                "Nice",
                "Off the hunk's end",
                "Past the hunk"
            ]
        );
        let unplaced: Vec<_> = window
            .within("unplaced-annotations")
            .find_all_by_role(Role::Note)
            .into_iter()
            .map(|note| note.label().unwrap().to_owned())
            .collect();
        assert_eq!(
            unplaced,
            ["Elsewhere", "Past the hunk", "Off the hunk's end"]
        );
        assert!(!shown(window, "decision-actions"));
    });
}

#[gpui_kit::test]
fn a_decided_diff_taller_than_its_viewport_opens_at_its_first_file_header(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let decided = file(
        &daemon,
        NewSession {
            filing: review_filing("Long file", "/repos/beta"),
            snapshot: LONG_FILE_PATCH.to_owned(),
            description: None,
            attachments: Vec::new(),
        },
    );
    approve(&daemon, &decided);
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "nothing to review is shown", |window, _| {
        shown(window, "nothing-to-review") && shown(window, "show-done")
    });
    show_done(cx, window);
    wait_until(cx, window, "Done lists the decided session", |window, _| {
        listed_titles(window) == ["Long file"]
    });

    click_row(cx, window, &decided);

    wait_until(cx, window, "the decided diff is shown", |window, _| {
        labelled(window, "Approved") && labelled(window, "Diff for src/long.rs")
    });
    act(cx, window, |window, _| {
        let diff_top = window.find("diff-body").bounds().top();
        let headers = window.find_all_by_label("Collapse src/long.rs");
        let [header] = headers.as_slice() else {
            panic!(
                "expected one header for src/long.rs, found {}",
                headers.len()
            );
        };
        assert!(
            header
                .path()
                .contains(&ElementId::from(("diff-file", 0usize))),
            "the file header is pinned over the diff, so it opened scrolled into the file"
        );
        assert!(header.bounds().top() >= diff_top);
        let first_line = window
            .find_all("source")
            .into_iter()
            .find(|line| line.value() == Some("line 1"))
            .expect("the first line is shown");
        assert!(first_line.bounds().top() >= header.bounds().bottom());
        let last_line_shown = window
            .find_all("source")
            .iter()
            .any(|line| line.value() == Some("line 80") && line.visible());
        assert!(!last_line_shown, "the diff must overflow its viewport");
    });
}

#[gpui_kit::test]
fn a_decided_diff_shows_an_annotation_on_context_the_diff_would_fold(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let decided = file(
        &daemon,
        NewSession {
            filing: review_filing("Retries", "/repos/beta"),
            snapshot: WIDE_CONTEXT_PATCH.to_owned(),
            description: None,
            attachments: Vec::new(),
        },
    );
    decide(
        &daemon,
        &decided,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: None,
            annotations: vec![annotation(
                on_new("src/config.rs", 6, 6),
                "Folded at three lines of context",
            )],
        },
    );
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "nothing to review is shown", |window, _| {
        shown(window, "nothing-to-review") && shown(window, "show-done")
    });
    show_done(cx, window);
    wait_until(cx, window, "Done lists the decided session", |window, _| {
        listed_titles(window) == ["Retries"]
    });

    click_row(cx, window, &decided);

    wait_until(
        cx,
        window,
        "every carried line is shown, with the annotation inline",
        |window, _| {
            labelled(window, "Collapse src/config.rs")
                && window.find_all("source").len() == 21
                && notes(window) == ["Folded at three lines of context"]
        },
    );
    act(cx, window, |window, _| {
        assert!(!shown(window, "unplaced-annotations"));
    });
}

#[gpui_kit::test]
fn a_session_decided_in_the_app_moves_to_done_and_the_next_pending_one_opens(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    let staying = file(&daemon, annotate_session("Staying", "/repos/alpha"));
    let leaving = file(&daemon, annotate_session("Leaving", "/repos/alpha"));
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "both sessions are listed", |window, _| {
        listed_titles(window).len() == 2
    });
    click_row(cx, window, &leaving);
    wait_until(cx, window, "the decision actions are shown", |window, _| {
        shown(window, "decision-actions")
    });

    act(cx, window, |window, cx| {
        window.click("comment-toggle", cx);
        window.click("decision-comment", cx);
        window.input("Not now", cx);
        choose_verdict(window, cx, Verdict::Dismissed);
    });

    wait_until(
        cx,
        window,
        "the staying session is open and decidable and Done is offered",
        |window, _| {
            listed_titles(window) == ["Staying"]
                && shown(window, "decision-actions")
                && shown(window, "show-done")
        },
    );
    show_done(cx, window);
    wait_until(
        cx,
        window,
        "Done lists the dismissed session",
        |window, _| listed_titles(window) == ["Leaving"],
    );
    click_row(cx, window, &leaving);
    wait_until(
        cx,
        window,
        "the dismissed session opens read-only",
        |window, _| {
            labelled(window, "Dismissed")
                && labelled(window, "Not now")
                && !shown(window, "decision-actions")
        },
    );
    act(cx, window, |window, _| {
        let label_of = |id: &'static str| window.find(id).label().unwrap().to_owned();
        assert_eq!(label_of("session-title"), "Leaving");
        assert_eq!(label_of("session-group"), "/repos/alpha");
        assert_eq!(label_of("session-kind"), "Annotate");
    });
    back_to_pending(cx, window);
    wait_until(
        cx,
        window,
        "the pending sessions are listed again",
        |window, _| listed_titles(window) == ["Staying"],
    );
    click_row(cx, window, &staying);
    wait_until(
        cx,
        window,
        "the pending session is decidable again",
        |window, _| shown(window, "decision-actions") && !shown(window, "recorded-decision"),
    );
}

#[gpui_kit::test]
fn leaving_done_closes_the_decided_session_it_had_open(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    file(&daemon, annotate_session("Waiting", "/repos/alpha"));
    let decided = file(&daemon, annotate_session("Plan", "/repos/alpha"));
    approve(&daemon, &decided);
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the decided session is offered", |window, _| {
        shown(window, "show-done")
    });
    show_done(cx, window);
    wait_until(cx, window, "the decided session is listed", |window, _| {
        listed_titles(window) == ["Plan"]
    });
    click_row(cx, window, &decided);
    wait_until(cx, window, "the decided session is open", |window, _| {
        labelled(window, "Approved")
    });

    back_to_pending(cx, window);

    wait_until(
        cx,
        window,
        "the pending sessions are listed and nothing is open",
        |window, _| listed_titles(window) == ["Waiting"] && shown(window, "no-open-session"),
    );
}

#[gpui_kit::test]
fn a_pending_session_stays_open_across_a_visit_to_done(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let waiting = file(&daemon, annotate_session("Waiting", "/repos/alpha"));
    let decided = file(&daemon, annotate_session("Plan", "/repos/alpha"));
    approve(&daemon, &decided);
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the waiting session is listed", |window, _| {
        listed_titles(window) == ["Waiting"] && shown(window, "show-done")
    });
    click_row(cx, window, &waiting);
    wait_until(cx, window, "the waiting session is open", |window, _| {
        shown(window, "decision-actions")
    });
    show_done(cx, window);
    wait_until(cx, window, "the decided session is listed", |window, _| {
        listed_titles(window) == ["Plan"]
    });

    back_to_pending(cx, window);

    wait_until(
        cx,
        window,
        "the waiting session is still open and decidable",
        |window, _| {
            listed_titles(window) == ["Waiting"]
                && shown(window, "decision-actions")
                && !shown(window, "no-open-session")
        },
    );
}

#[gpui_kit::test]
fn done_offers_its_sessions_to_select_while_nothing_is_pending(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let decided = file(&daemon, annotate_session("Plan", "/repos/alpha"));
    approve(&daemon, &decided);
    let window = start_app(daemon.home(), cx);
    wait_until(
        cx,
        window,
        "nothing to review is shown beside a sidebar offering only Done",
        |window, _| {
            shown(window, "nothing-to-review")
                && shown(window, "show-done")
                && sidebar_statuses(window).is_empty()
        },
    );

    show_done(cx, window);

    wait_until(
        cx,
        window,
        "Done offers its sessions to select",
        |window, _| {
            listed_titles(window) == ["Plan"]
                && shown(window, "no-open-session")
                && !shown(window, "nothing-to-review")
        },
    );

    back_to_pending(cx, window);

    wait_until(
        cx,
        window,
        "nothing to review is shown again",
        |window, _| shown(window, "nothing-to-review") && !shown(window, "no-open-session"),
    );
}

#[gpui_kit::test]
fn leaving_done_with_nothing_pending_says_nothing_is_left_to_review(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    let decided = file(&daemon, annotate_session("Plan", "/repos/alpha"));
    approve(&daemon, &decided);
    let window = start_app(daemon.home(), cx);
    wait_until(cx, window, "the decided session is offered", |window, _| {
        shown(window, "show-done")
    });
    show_done(cx, window);
    wait_until(cx, window, "the decided session is listed", |window, _| {
        listed_titles(window) == ["Plan"]
    });
    click_row(cx, window, &decided);
    wait_until(cx, window, "the decided session is open", |window, _| {
        labelled(window, "Approved")
    });

    back_to_pending(cx, window);

    wait_until(
        cx,
        window,
        "nothing to review is shown with nothing open",
        |window, _| {
            listed_titles(window).is_empty()
                && shown(window, "nothing-to-review")
                && !labelled(window, "Approved")
        },
    );
}

#[gpui_kit::test]
fn a_decided_session_opened_by_url_is_listed_under_done(cx: &mut TestAppContext) {
    let daemon = TestDaemon::start();
    file(&daemon, annotate_session("Waiting", "/repos/alpha"));
    let decided = file(&daemon, annotate_session("Plan", "/repos/alpha"));
    approve(&daemon, &decided);
    let window = start_app(daemon.home(), cx);
    wait_until(
        cx,
        window,
        "the pending sessions are listed",
        |window, _| listed_titles(window) == ["Waiting"] && shown(window, "show-done"),
    );

    open_url_of(cx, decided);

    wait_until(
        cx,
        window,
        "the decided session is open and listed under done",
        |window, _| {
            open_session_title(window).as_deref() == Some("Plan")
                && labelled(window, "Approved")
                && listed_titles(window) == ["Plan"]
                && shown(window, "back-to-pending")
        },
    );
}

#[gpui_kit::test]
fn a_decided_session_opened_by_url_before_the_queue_arrives_is_listed_under_done(
    cx: &mut TestAppContext,
) {
    let daemon = TestDaemon::start();
    file(&daemon, annotate_session("Waiting", "/repos/alpha"));
    let decided = file(&daemon, annotate_session("Plan", "/repos/alpha"));
    approve(&daemon, &decided);
    let window = start_app(daemon.home(), cx);
    let queue_arrived = cx
        .update_window(window, |_, window, cx| {
            window.render_frame(cx);
            shown(window, "show-done")
        })
        .unwrap();
    assert!(
        !queue_arrived,
        "the queue arrived before the url was opened"
    );

    open_url_of(cx, decided);

    wait_until(
        cx,
        window,
        "the decided session is open and listed under done",
        |window, _| {
            open_session_title(window).as_deref() == Some("Plan")
                && labelled(window, "Approved")
                && listed_titles(window) == ["Plan"]
                && shown(window, "back-to-pending")
        },
    );
}
