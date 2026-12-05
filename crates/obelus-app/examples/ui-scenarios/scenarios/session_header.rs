use gpui_kit::ElementId;
use gpui_kit::test::TestWindowExt;
use obelus_app::test_support::{
    is_verdict_menu_open, is_verdict_staged, listed_titles, open_verdict_menu, pick_offered_verdict,
};
use obelus_protocol::Verdict;
use obelus_protocol::test_support::{annotate_session, review_session};

use crate::harness::{Harness, USER_HOME};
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
    Scenario {
        name: "request-changes-staged",
        run: request_changes_staged,
    },
    Scenario {
        name: "dismiss-staged",
        run: dismiss_staged,
    },
    Scenario {
        name: "group-under-user-home",
        run: group_under_user_home,
    },
];

fn group_under_user_home(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(review_session(
        "Tighten socket error handling",
        format!("{USER_HOME}/repos/beta"),
    ))?;
    harness.wait_until("the filed session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(ElementId::Name(id.as_str().to_owned().into()), cx);
    })?;
    harness.wait_until("the session header names the group", |window, _| {
        window.try_find("session-group").is_some()
    })
}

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
    harness.update_window(open_verdict_menu)?;
    harness.wait_until("the verdicts are offered", |window, _| {
        is_verdict_menu_open(window)
    })
}

fn request_changes_staged(harness: &mut Harness) -> anyhow::Result<()> {
    stage(harness, Verdict::ChangesRequested)
}

fn dismiss_staged(harness: &mut Harness) -> anyhow::Result<()> {
    stage(harness, Verdict::Dismissed)
}

fn stage(harness: &mut Harness, verdict: Verdict) -> anyhow::Result<()> {
    write_comment(harness)?;
    harness.update_window(open_verdict_menu)?;
    harness.wait_until("the verdicts are offered", |window, _| {
        is_verdict_menu_open(window)
    })?;
    harness.update_window(|window, cx| pick_offered_verdict(window, cx, verdict))?;
    harness.wait_until("the verdict is staged on the button", |window, _| {
        !is_verdict_menu_open(window) && is_verdict_staged(window, verdict)
    })
}

fn write_comment(harness: &mut Harness) -> anyhow::Result<()> {
    harness.file(annotate_session("Draft the release plan", "/repos/alpha"))?;
    let id = harness.file(review_session(
        "Tighten socket error handling",
        "/repos/beta",
    ))?;
    harness.wait_until("the filed sessions are listed", |window, _| {
        listed_titles(window).len() == 2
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
