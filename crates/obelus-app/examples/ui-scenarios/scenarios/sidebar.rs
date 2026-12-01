use gpui_kit::Role;
use gpui_kit::test::TestQueryExt;
use obelus_protocol::test_support::{annotate_session, review_session};

use crate::harness::Harness;
use crate::scenarios::Scenario;

pub const SCENARIOS: &[Scenario] = &[Scenario {
    name: "queue-across-groups",
    run: queue_across_groups,
}];

fn queue_across_groups(harness: &mut Harness) -> anyhow::Result<()> {
    harness.file(annotate_session("Draft the release notes", "/repos/alpha"))?;
    harness.file(review_session(
        "Tighten socket error handling",
        "/repos/beta",
    ))?;
    harness.file(review_session("Rename the queue module", "/repos/alpha"))?;
    harness.wait_until(
        "the filed sessions are listed in two groups",
        |window, _| {
            window.find_all_by_role(Role::List).len() == 2
                && window.find_all_by_role(Role::ListItem).len() == 3
        },
    )
}
