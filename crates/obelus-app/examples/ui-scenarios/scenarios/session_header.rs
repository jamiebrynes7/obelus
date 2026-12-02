use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{ElementId, Role};
use obelus_protocol::test_support::{annotate_session, review_session};

use crate::harness::Harness;
use crate::scenarios::Scenario;

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "decision-with-comment",
        run: decision_with_comment,
    },
    Scenario {
        name: "decision-with-hidden-comment",
        run: decision_with_hidden_comment,
    },
    Scenario {
        name: "other-verdicts",
        run: other_verdicts,
    },
];

fn decision_with_comment(harness: &mut Harness) -> anyhow::Result<()> {
    write_comment(harness)?;
    harness.wait_until("a frame is rendered after typing the comment", |_, _| true)
}

fn decision_with_hidden_comment(harness: &mut Harness) -> anyhow::Result<()> {
    write_comment(harness)?;
    harness.update_window(|window, cx| window.click("comment-toggle", cx))?;
    harness.wait_until("the written comment is hidden", |window, _| {
        window.try_find("decision-comment").is_none()
    })
}

fn other_verdicts(harness: &mut Harness) -> anyhow::Result<()> {
    write_comment(harness)?;
    harness.update_window(|window, cx| window.within("verdicts").click("popup", cx))?;
    harness.wait_until("the other verdicts are offered", |window, _| {
        window.try_find("popup-menu").is_some()
    })
}

fn write_comment(harness: &mut Harness) -> anyhow::Result<()> {
    harness.file(annotate_session("Draft the release plan", "/repos/alpha"))?;
    let id = harness.file(review_session(
        "Tighten socket error handling",
        "/repos/beta",
    ))?;
    harness.wait_until("the filed sessions are listed", |window, _| {
        window.find_all_by_role(Role::ListItem).len() == 2
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })?;
    harness.wait_until("the decision actions are shown", |window, _| {
        window.try_find("decision-actions").is_some()
    })?;
    harness.update_window(|window, cx| {
        window.click("comment-toggle", cx);
        window.click("decision-comment", cx);
        window.input("Close. Log the socket path when the bind fails.", cx);
    })
}
