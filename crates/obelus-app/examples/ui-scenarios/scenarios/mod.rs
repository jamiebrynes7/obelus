mod content;
mod sidebar;

use crate::harness::Harness;

pub struct Scenario {
    pub name: &'static str,
    pub run: fn(&mut Harness) -> anyhow::Result<()>,
}

const GROUPS: &[&[Scenario]] = &[sidebar::SCENARIOS, content::SCENARIOS];

pub fn all() -> impl Iterator<Item = &'static Scenario> {
    GROUPS.iter().copied().flatten()
}
