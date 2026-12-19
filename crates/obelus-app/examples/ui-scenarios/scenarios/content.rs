use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{Role, point, px};
use obelus_app::test_support::{listed_titles, session_row_id};
use obelus_protocol::NewSession;
use obelus_protocol::test_support::{annotate_filing, review_session};

use crate::harness::Harness;
use crate::scenarios::Scenario;

const RELEASE_PLAN: &str = "# Release plan\n\nShip the queue *before* the diff view.\n\n- File sessions\n- Decide them\n\n```rust\nfn main() {}\n```\n\n| Step | Owner |\n| --- | --- |\n| Cut | Ada |\n\n> Nothing ships on a Friday.\n";

const FOOTNOTED_PLAN: &str = "# Release plan\n\nShip the queue first.[^why]\n\n[^why]: The diff view needs the queue.\n\n    It waits on two pieces:\n\n    - filing\n    - deciding\n\n    ```rust\n    fn main() {}\n    ```\n";

const SPEC_WITH_FRONT_MATTER: &str = "---\nDate: 2026-12-18\nSupersedes: docs/specs/2026-11-28-obelus.md §Store (session files), §Protocol (requests and events)\nStatus: draft\n---\n\n# Unread sessions\n\n## Purpose\n\nA glance at the pending list cannot tell the sessions apart.\n";

const SPEC_WITH_NESTED_FRONT_MATTER: &str = "---\nDate: 2026-12-18\nauthors:\n  - Ada\n  - Grace\n---\n\n# Unread sessions\n\n## Purpose\n\nA glance at the pending list cannot tell the sessions apart.\n";

const SPEC_WITH_FRONT_MATTER_MAPPING_VALUE: &str = "---\nDate: 2026-12-18\nowner:\n  name: Ada\n  teams: [queue, diff]\nsummary: |\n  Unread sessions stand out.\n  Reading one clears it.\n---\n\n# Unread sessions\n\n## Purpose\n\nA glance at the pending list cannot tell the sessions apart.\n";

pub const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "open-front-matter-mapping-value-session",
        run: open_front_matter_mapping_value_session,
    },
    Scenario {
        name: "open-front-matter-session",
        run: open_front_matter_session,
    },
    Scenario {
        name: "open-nested-front-matter-session",
        run: open_nested_front_matter_session,
    },
    Scenario {
        name: "nothing-pending",
        run: nothing_pending,
    },
    Scenario {
        name: "open-footnoted-session",
        run: open_footnoted_session,
    },
    Scenario {
        name: "open-annotate-session",
        run: open_annotate_session,
    },
    Scenario {
        name: "nothing-open-as-obelusd-stops",
        run: nothing_open_as_obelusd_stops,
    },
    Scenario {
        name: "session-opened-as-obelusd-stops",
        run: session_opened_as_obelusd_stops,
    },
    Scenario {
        name: "sidebar-hidden",
        run: sidebar_hidden,
    },
    Scenario {
        name: "sidebar-resized",
        run: sidebar_resized,
    },
];

fn nothing_pending(harness: &mut Harness) -> anyhow::Result<()> {
    harness.wait_until("nothing to review is shown", |window, _| {
        window.try_find("nothing-to-review").is_some()
    })
}

pub fn open_annotate_session(harness: &mut Harness) -> anyhow::Result<()> {
    harness.file(review_session(
        "Tighten socket error handling",
        "/repos/beta",
    ))?;
    let id = harness.file(NewSession {
        filing: annotate_filing("Draft the release plan", "/repos/alpha"),
        snapshot: RELEASE_PLAN.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.wait_until("the filed sessions are listed", |window, _| {
        listed_titles(window).len() == 2
    })?;
    harness.update_window(|window, cx| {
        window.click(session_row_id(&id), cx);
    })?;
    harness.wait_until("the markdown document is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    })
}

fn open_footnoted_session(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: annotate_filing("Draft the release plan", "/repos/alpha"),
        snapshot: FOOTNOTED_PLAN.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.wait_until("the filed session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(session_row_id(&id), cx);
    })?;
    harness.wait_until("the footnote is shown", |window, _| {
        !window.find_all_by_role(Role::DocFootnote).is_empty()
    })
}

fn nothing_open_as_obelusd_stops(harness: &mut Harness) -> anyhow::Result<()> {
    harness.file(review_session(
        "Tighten socket error handling",
        "/repos/beta",
    ))?;
    harness.wait_until("the filed session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.stop_daemon();
    harness.wait_until("the main pane says obelusd is unreachable", |window, _| {
        window.try_find("disconnected").is_some()
    })
}

fn session_opened_as_obelusd_stops(harness: &mut Harness) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: annotate_filing("Draft the release plan", "/repos/alpha"),
        snapshot: RELEASE_PLAN.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.wait_until("the filed session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.stop_daemon();
    harness.update_window(|window, cx| {
        window.click(session_row_id(&id), cx);
    })?;
    harness.wait_until("the open session waits for obelusd", |window, _| {
        window.try_find("session-waiting-for-obelusd").is_some() && listed_titles(window).is_empty()
    })
}

fn sidebar_hidden(harness: &mut Harness) -> anyhow::Result<()> {
    open_annotate_session(harness)?;
    harness.update_window(|window, cx| window.click("sidebar-toggle", cx))?;
    harness.wait_until("the document takes the full width", |window, _| {
        window
            .try_find_by_label("Tighten socket error handling")
            .is_none()
            && window.try_find_by_label("Show sidebar").is_some()
    })
}

fn sidebar_resized(harness: &mut Harness) -> anyhow::Result<()> {
    open_annotate_session(harness)?;
    harness.update_window(|window, cx| {
        let content = window.find("content").bounds();
        let y = content.center().y;
        window.drag(point(content.left() - px(2.), y), point(px(420.), y), cx);
    })?;
    harness.wait_until("the sidebar is dragged wider", |window, _| {
        window.find("content").bounds().left() == px(420.)
    })
}

fn open_front_matter_session(harness: &mut Harness) -> anyhow::Result<()> {
    open_single_document(harness, SPEC_WITH_FRONT_MATTER)
}

fn open_nested_front_matter_session(harness: &mut Harness) -> anyhow::Result<()> {
    open_single_document(harness, SPEC_WITH_NESTED_FRONT_MATTER)
}

fn open_front_matter_mapping_value_session(harness: &mut Harness) -> anyhow::Result<()> {
    open_single_document(harness, SPEC_WITH_FRONT_MATTER_MAPPING_VALUE)
}

fn open_single_document(harness: &mut Harness, snapshot: &str) -> anyhow::Result<()> {
    let id = harness.file(NewSession {
        filing: annotate_filing("Unread sessions", "/repos/alpha"),
        snapshot: snapshot.to_owned(),
        description: None,
        attachments: Vec::new(),
    })?;
    harness.wait_until("the filed session is listed", |window, _| {
        listed_titles(window).len() == 1
    })?;
    harness.update_window(|window, cx| {
        window.click(session_row_id(&id), cx);
    })?;
    harness.wait_until("the markdown document is shown", |window, _| {
        window.try_find("markdown-doc").is_some()
    })
}
