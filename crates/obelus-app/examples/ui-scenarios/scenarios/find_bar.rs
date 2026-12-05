use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, Window};

use crate::harness::Harness;
use crate::scenarios::Scenario;
use crate::scenarios::content::open_annotate_session;
use crate::scenarios::diff::open_review_session;
use crate::scenarios::recorded_decision::decided_annotate_session;

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "review-diff-find",
        run: review_diff_find,
    },
    Scenario {
        name: "review-diff-find-stepped",
        run: review_diff_find_stepped,
    },
    Scenario {
        name: "review-diff-find-match-case",
        run: review_diff_find_match_case,
    },
    Scenario {
        name: "review-diff-find-no-match",
        run: review_diff_find_no_match,
    },
    Scenario {
        name: "split-diff-find",
        run: split_diff_find,
    },
    Scenario {
        name: "doc-find",
        run: doc_find,
    },
    Scenario {
        name: "decided-annotate-session-find",
        run: decided_annotate_session_find,
    },
];

fn find(harness: &mut Harness, text: &str) -> anyhow::Result<()> {
    harness.update_window(|window, cx| {
        window.press("cmd-f", cx);
        window.input(text, cx);
    })
}

fn counts(expected: &str) -> impl FnMut(&mut Window, &mut App) -> bool + '_ {
    move |window, _| {
        window
            .try_find("find-count")
            .is_some_and(|count| count.label() == Some(expected))
    }
}

fn review_diff_find(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_session(harness)?;
    find(harness, "path")?;
    harness.wait_until("the first of the matches is current", counts("1 of 11"))
}

fn review_diff_find_stepped(harness: &mut Harness) -> anyhow::Result<()> {
    review_diff_find(harness)?;
    harness.update_window(|window, cx| {
        window.press("enter", cx);
        window.press("enter", cx);
    })?;
    harness.wait_until("the third match is current", counts("3 of 11"))
}

fn review_diff_find_match_case(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_session(harness)?;
    find(harness, "Path")?;
    harness.update_window(|window, cx| window.click("match-case", cx))?;
    harness.wait_until("only the capitalised matches count", counts("1 of 4"))
}

fn review_diff_find_no_match(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_session(harness)?;
    find(harness, "nowhere")?;
    harness.wait_until("nothing matches", counts("No matches"))
}

fn split_diff_find(harness: &mut Harness) -> anyhow::Result<()> {
    open_review_session(harness)?;
    harness.update_window(|window, cx| window.click("split-diff", cx))?;
    find(harness, "bind")?;
    harness.wait_until("both sides' binds match", counts("1 of 5"))
}

fn doc_find(harness: &mut Harness) -> anyhow::Result<()> {
    open_annotate_session(harness)?;
    find(harness, "ship")?;
    harness.wait_until("both blocks that say ship match", counts("1 of 2"))
}

fn decided_annotate_session_find(harness: &mut Harness) -> anyhow::Result<()> {
    decided_annotate_session(harness)?;
    find(harness, "queue")?;
    harness.wait_until("the queue is found in the decided doc", counts("1 of 1"))
}
