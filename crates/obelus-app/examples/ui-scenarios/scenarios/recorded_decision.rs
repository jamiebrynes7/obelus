use std::path::PathBuf;

use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{ElementId, Role};
use obelus_protocol::test_support::{annotate_filing, lines, review_filing};
use obelus_protocol::{Annotation, NewSession, Ruling, SessionId, Side, Verdict};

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
        name: "decided-annotate-session",
        run: decided_annotate_session,
    },
];

fn decided_review_session(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: review_filing("Tighten socket error handling", "/repos/beta"),
        snapshot: SOCKET_PATCH.to_owned(),
        description: None,
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: Some("Close. Log the socket path when the bind fails.".to_owned()),
            annotations: vec![
                annotation(
                    "src/socket.rs",
                    Some(Side::Old),
                    4,
                    5,
                    "Keep the panic message.",
                ),
                annotation(
                    "src/socket.rs",
                    Some(Side::New),
                    4,
                    7,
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
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: None,
            annotations: vec![
                annotation(
                    "src/socket.rs",
                    Some(Side::New),
                    4,
                    7,
                    "Return the error rather than logging it here.",
                ),
                annotation(
                    "src/socket.rs",
                    Some(Side::New),
                    40,
                    42,
                    "This caller still unwraps the bind.",
                ),
                annotation(
                    "src/listener.rs",
                    Some(Side::New),
                    12,
                    12,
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
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::ChangesRequested,
            comment: None,
            annotations: vec![annotation(
                "src/config.rs",
                Some(Side::New),
                6,
                6,
                "Read the timeout from the environment too.",
            )],
        },
    )?;
    open_from_done(harness, &id)?;
    harness.wait_until("the diff is shown with its comment inline", |window, _| {
        window.find_all_by_role(Role::Note).len() == 1
    })
}

fn decided_annotate_session(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: annotate_filing("Draft the release plan", "/repos/alpha"),
        snapshot: RELEASE_PLAN.to_owned(),
        description: None,
    })?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::Approved,
            comment: None,
            annotations: vec![annotation(
                "/repos/alpha/release-plan.md",
                None,
                3,
                3,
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
        window.find_all_by_role(Role::ListItem).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })
}

fn annotation(file: &str, side: Option<Side>, first: u32, last: u32, comment: &str) -> Annotation {
    Annotation {
        file: PathBuf::from(file),
        side,
        lines: lines(first, last),
        quote: String::new(),
        comment: comment.to_owned(),
    }
}
