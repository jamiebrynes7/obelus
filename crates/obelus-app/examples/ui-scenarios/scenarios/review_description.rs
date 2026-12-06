use gpui_kit::ElementId;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use obelus_app::test_support::listed_titles;
use obelus_protocol::test_support::review_filing;
use obelus_protocol::{NewSession, Ruling, SessionId, Verdict};

use crate::harness::Harness;
use crate::scenarios::Scenario;

const SOCKET_PATCH: &str = include_str!("../../../tests/fixtures/socket.patch");
const SOCKET_DESCRIPTION: &str = "## What changed\n\n`bind` returns the bind error instead of panicking, so `obelusd` can report a socket that is already in use.\n\n## Where to look\n\n- `src/socket.rs`: the new signature and the error it logs.\n- Whether logging here **and** returning the error reports it twice.\n";

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "review-description",
        run: review_description,
    },
    Scenario {
        name: "review-description-collapsed",
        run: review_description_collapsed,
    },
    Scenario {
        name: "review-long-description",
        run: review_long_description,
    },
    Scenario {
        name: "decided-review-session-with-description",
        run: decided_review_session_with_description,
    },
    Scenario {
        name: "review-description-find",
        run: review_description_find,
    },
];

fn described_review(harness: &Harness) -> anyhow::Result<SessionId> {
    harness.file(NewSession {
        filing: review_filing("Tighten socket error handling", "/repos/beta"),
        snapshot: SOCKET_PATCH.to_owned(),
        description: Some(SOCKET_DESCRIPTION.to_owned()),
        attachments: Vec::new(),
    })
}

fn open_listed(harness: &mut Harness, id: &SessionId) -> anyhow::Result<()> {
    harness.wait_until("the session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })
}

fn review_description(harness: &mut Harness) -> anyhow::Result<()> {
    let id = described_review(harness)?;
    open_listed(harness, &id)?;
    harness.wait_until("the description is shown above the diff", |window, _| {
        window.try_find("review-description-text").is_some()
            && window.try_find_by_label("Collapse src/socket.rs").is_some()
    })
}

fn review_long_description(harness: &mut Harness) -> anyhow::Result<()> {
    let steps: String = (1..=30)
        .map(|step| format!("{step}. Read step {step} of the change.\n"))
        .collect();
    let id = harness.file(NewSession {
        filing: review_filing("Tighten socket error handling", "/repos/beta"),
        snapshot: SOCKET_PATCH.to_owned(),
        description: Some(format!("## Where to look\n\n{steps}")),
        attachments: Vec::new(),
    })?;
    open_listed(harness, &id)?;
    harness.wait_until(
        "the long description is shown above the diff",
        |window, _| {
            window.try_find("review-description-text").is_some()
                && window.try_find_by_label("Collapse src/socket.rs").is_some()
        },
    )
}

fn review_description_find(harness: &mut Harness) -> anyhow::Result<()> {
    review_description(harness)?;
    harness.update_window(|window, cx| {
        window.press("cmd-f", cx);
        window.input("bind", cx);
    })?;
    harness.wait_until("a bind in the diff is the current match", |window, _| {
        window
            .try_find("find-count")
            .is_some_and(|count| count.label().is_some_and(|label| label.starts_with("1 of")))
    })
}

fn review_description_collapsed(harness: &mut Harness) -> anyhow::Result<()> {
    review_description(harness)?;
    harness.update_window(|window, cx| window.click("toggle-review-description", cx))?;
    harness.wait_until("the description is collapsed", |window, _| {
        window.try_find("review-description-text").is_none()
            && window.try_find_by_label("Show description").is_some()
    })
}

fn decided_review_session_with_description(harness: &mut Harness) -> anyhow::Result<()> {
    let id = described_review(harness)?;
    harness.decide(
        &id,
        Ruling {
            verdict: Verdict::Approved,
            comment: Some("Looks right.".to_owned()),
            annotations: vec![],
        },
    )?;
    harness.wait_until("Done is offered below the queue", |window, _| {
        window.try_find("show-done").is_some()
    })?;
    harness.update_window(|window, cx| window.click("show-done", cx))?;
    open_listed(harness, &id)?;
    harness.wait_until(
        "the decided diff is shown with its description",
        |window, _| {
            window.try_find("recorded-decision").is_some()
                && window.try_find("review-description-text").is_some()
        },
    )
}
