use gpui_kit::test::TestWindowExt;
use obelus_app::test_support::{
    is_row_menu_open, listed_pending_groups, listed_titles, listed_unread_titles, open_row_menu,
};
use obelus_protocol::test_support::{annotate_session, review_session};
use obelus_protocol::{Ruling, Verdict};

use crate::harness::Harness;
use crate::scenarios::Scenario;

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "queue-across-groups",
        run: queue_across_groups,
    },
    Scenario {
        name: "queue-read-and-unread",
        run: queue_read_and_unread,
    },
    Scenario {
        name: "pending-row-menu",
        run: pending_row_menu,
    },
    Scenario {
        name: "done-offered",
        run: done_offered,
    },
    Scenario {
        name: "done-view",
        run: done_view,
    },
    Scenario {
        name: "done-offered-with-nothing-pending",
        run: done_offered_with_nothing_pending,
    },
];

fn queue_across_groups(harness: &mut Harness) -> anyhow::Result<()> {
    harness.file(annotate_session("Draft the release notes", "/repos/alpha"))?;
    harness.file(review_session(
        "Tighten socket error handling",
        "/repos/beta",
    ))?;
    harness.file(review_session("Rename the queue module", "/repos/alpha"))?;
    harness.wait_until(
        "the filed sessions are listed in two groups",
        |window, _| listed_pending_groups(window).len() == 2 && listed_titles(window).len() == 3,
    )
}

fn queue_read_and_unread(harness: &mut Harness) -> anyhow::Result<()> {
    let read = harness.file(annotate_session("Draft the release notes", "/repos/alpha"))?;
    harness.file(review_session(
        "Tighten socket error handling",
        "/repos/beta",
    ))?;
    harness.file(review_session("Rename the queue module", "/repos/alpha"))?;
    harness.mark_read(&read)?;
    harness.wait_until("one session is listed read and two unread", |window, _| {
        listed_titles(window).len() == 3 && listed_unread_titles(window).len() == 2
    })
}

fn pending_row_menu(harness: &mut Harness) -> anyhow::Result<()> {
    queue_read_and_unread(harness)?;
    harness.update_window(|window, cx| open_row_menu(window, cx, "Rename the queue module"))?;
    harness.wait_until("the unread row's menu is open", |window, _| {
        is_row_menu_open(window)
    })
}

fn done_offered(harness: &mut Harness) -> anyhow::Result<()> {
    file_pending_and_decided_sessions(harness)?;
    harness.wait_until("Done is offered below the queue", |window, _| {
        window.try_find("show-done").is_some() && listed_titles(window).len() == 1
    })
}

fn done_view(harness: &mut Harness) -> anyhow::Result<()> {
    file_pending_and_decided_sessions(harness)?;
    harness.wait_until("Done is offered below the queue", |window, _| {
        window.try_find("show-done").is_some()
    })?;
    harness.update_window(|window, cx| window.click("show-done", cx))?;
    harness.wait_until("Done lists the decided sessions", |window, _| {
        listed_titles(window).len() == 3
    })
}

fn done_offered_with_nothing_pending(harness: &mut Harness) -> anyhow::Result<()> {
    file_decided_sessions(harness)?;
    harness.wait_until("Done is offered with nothing to review", |window, _| {
        window.try_find("show-done").is_some() && window.try_find("nothing-to-review").is_some()
    })
}

fn file_pending_and_decided_sessions(harness: &mut Harness) -> anyhow::Result<()> {
    harness.file(annotate_session("Draft the release notes", "/repos/alpha"))?;
    file_decided_sessions(harness)
}

fn file_decided_sessions(harness: &mut Harness) -> anyhow::Result<()> {
    for (title, verdict) in [
        ("Rename the queue module", Verdict::Approved),
        ("Tighten socket error handling", Verdict::ChangesRequested),
        ("Spike a tray icon", Verdict::Dismissed),
    ] {
        let id = harness.file(annotate_session(title, "/repos/beta"))?;
        harness.decide(
            &id,
            Ruling {
                verdict,
                comment: None,
                annotations: Vec::new(),
            },
        )?;
    }
    Ok(())
}
