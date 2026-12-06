mod content;
mod diff;
mod drawn_image;
mod file_tree;
mod find_bar;
mod lightbox;
mod markdown;
mod recorded_decision;
mod review_description;
mod session_header;
mod sidebar;

use crate::harness::Harness;

pub struct Scenario {
    pub name: &'static str,
    pub run: fn(&mut Harness) -> anyhow::Result<()>,
}

const GROUPS: &[&[Scenario]] = &[
    sidebar::SCENARIOS,
    content::SCENARIOS,
    markdown::SCENARIOS,
    drawn_image::SCENARIOS,
    lightbox::SCENARIOS,
    session_header::SCENARIOS,
    recorded_decision::SCENARIOS,
    diff::SCENARIOS,
    file_tree::SCENARIOS,
    find_bar::SCENARIOS,
    review_description::SCENARIOS,
];

pub fn all() -> impl Iterator<Item = &'static Scenario> {
    GROUPS.iter().copied().flatten()
}
