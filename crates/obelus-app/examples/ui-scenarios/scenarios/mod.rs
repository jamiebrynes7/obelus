mod content;
mod decision_bar;
mod diff;
mod sidebar;

use crate::harness::Harness;

pub struct Scenario {
    pub name: &'static str,
    pub run: fn(&mut Harness) -> anyhow::Result<()>,
}

const GROUPS: &[&[Scenario]] = &[
    sidebar::SCENARIOS,
    content::SCENARIOS,
    decision_bar::SCENARIOS,
    diff::SCENARIOS,
];

pub fn all() -> impl Iterator<Item = &'static Scenario> {
    GROUPS.iter().copied().flatten()
}
