use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{ElementId, Role};
use obelus_app::test_support::listed_titles;
use obelus_protocol::test_support::{annotate_filing, file_lines, review_filing};
use obelus_protocol::{Anchor, Annotation, DiffLines, NewSession, Ruling, SessionId, Verdict};

use crate::harness::Harness;
use crate::scenarios::Scenario;

const SOCKET_PATCH: &str = include_str!("../../../tests/fixtures/socket.patch");
const WIDE_CONTEXT_PATCH: &str = include_str!("../../../tests/fixtures/wide-context.patch");
const RELEASE_PLAN: &str = "# Release plan\n\nShip the queue *before* the diff view.\n\n- File sessions\n- Decide them\n\n> Nothing ships on a Friday.\n";

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "decided-review-session",
        run: decided_review_session,
    },
    Scenario {
        name: "decided-review-session-with-unshown-comments",
        run: decided_review_session_with_unshown_comments,
    },
    Scenario {
        name: "decided-review-session-with-comment-on-folded-context",
        run: decided_review_session_with_comment_on_folded_context,
    },
    Scenario {
        name: "decided-review-session-taller-than-the-window",
        run: decided_review_session_taller_than_the_window,
    },
    Scenario {
        name: "decided-annotate-session",
        run: decided_annotate_session,
    },
];

fn decided_review_session(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Tighten socket error handling", "/repos/beta"),
        snapshot: SOCKET_PATCH.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: Some("Close. Log the socket path when the bind fails.".to_owned()),
            annotations: vec![
                annotation(on_old("src/socket.rs", 4, 5), "Keep the panic message."),
                annotation(
                    Anchor::Diff(DiffLines::OldAndNew {
                        old: file_lines("src/socket.rs", 4, 5),
                        new: file_lines("src/socket.rs", 4, 7),
                    }),
                    "Return the error rather than logging it here.",
                ),
            ],
        },
    )?;
    open_from_done(harness, &id)?;
    harness.wait_until("the diff is shown with its decision", |window, _| {
        window.try_find("recorded-decision").is_some()
            && window.find_all_by_role(Role::Note).len() == 2
    })
}

fn decided_review_session_with_unshown_comments(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Tighten socket error handling", "/repos/beta"),
        snapshot: SOCKET_PATCH.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: None,
            annotations: vec![
                annotation(
                    on_new("src/socket.rs", 4, 7),
                    "Return the error rather than logging it here.",
                ),
                annotation(
                    on_new("src/socket.rs", 40, 42),
                    "This caller still unwraps the bind.",
                ),
                annotation(
                    on_new("src/listener.rs", 12, 12),
                    "Retry the bind here instead.",
                ),
            ],
        },
    )?;
    open_from_done(harness, &id)?;
    harness.wait_until(
        "the diff is shown with its decision and all three comments",
        |window, _| {
            window.try_find("recorded-decision").is_some()
                && window.find_all_by_role(Role::Note).len() == 3
        },
    )
}

fn decided_review_session_with_comment_on_folded_context(
    harness: &mut Harness,
) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Raise the default retries", "/repos/beta"),
        snapshot: WIDE_CONTEXT_PATCH.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: None,
            annotations: vec![annotation(
                on_new("src/config.rs", 6, 6),
                "Read the timeout from the environment too.",
            )],
        },
    )?;
    open_from_done(harness, &id)?;
    harness.wait_until("the diff is shown with its comment inline", |window, _| {
        window.find_all_by_role(Role::Note).len() == 1
    })
}

fn decided_review_session_taller_than_the_window(harness: &mut Harness) -> anyhow::Result<()> {
    let added_lines: String = (1..=60)
        .map(|line| format!("+    retry_attempt({line});\n"))
        .collect();
    let id = harness.file(NewSession {
        filing: review_filing("Retry every bind attempt", "/repos/beta"),
        snapshot: format!(
            "diff --git a/src/retries.rs b/src/retries.rs\nnew file mode 100644\n--- /dev/null\n+++ b/src/retries.rs\n@@ -0,0 +1,60 @@\n{added_lines}"
        ),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::Approved,
            comment: None,
            annotations: Vec::new(),
        },
    )?;
    open_from_done(harness, &id)?;
    harness.wait_until("the diff is shown with its decision", |window, _| {
        window.try_find("recorded-decision").is_some()
            && window
                .try_find_by_label("Diff for src/retries.rs")
                .is_some()
    })
}

pub fn decided_annotate_session(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: annotate_filing("Draft the release plan", "/repos/alpha"),
        snapshot: RELEASE_PLAN.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::Approved,
            comment: None,
            annotations: vec![annotation(
                Anchor::File(file_lines("/repos/alpha/doc.md", 3, 3).into()),
                "Say why the queue comes first.",
            )],
        },
    )?;
    open_from_done(harness, &id)?;
    harness.wait_until("the doc is shown with its decision", |window, _| {
        window.try_find("recorded-decision").is_some()
            && window.find_all_by_role(Role::Note).len() == 1
    })
}

fn open_from_done(harness: &mut Harness, id: &SessionId) -> anyhow::Result<()> {
    harness.wait_until("Done is offered below the queue", |window, _| {
        window.try_find("show-done").is_some()
    })?;
    harness.update_window(|window, cx| window.click("show-done", cx))?;
    harness.wait_until("Done lists the decided session", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })
}

fn annotation(anchor: Anchor, comment: &str) -> Annotation {
    Annotation {
        anchor,
        quote: String::new(),
        comment: comment.to_owned(),
    }
}

fn on_old(file: &str, first: u32, last: u32) -> Anchor {
    Anchor::Diff(DiffLines::Old(file_lines(file, first, last)))
}

fn on_new(file: &str, first: u32, last: u32) -> Anchor {
    Anchor::Diff(DiffLines::New(file_lines(file, first, last)))
}
