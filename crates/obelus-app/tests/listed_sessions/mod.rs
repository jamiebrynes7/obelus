use gpui_kit::test::TestQueryExt;
use gpui_kit::{ElementId, Role, Window};

pub fn listed_titles(window: &Window) -> Vec<String> {
    let sidebar = ElementId::from("sidebar");
    window
        .find_all_by_role(Role::ListItem)
        .into_iter()
        .filter(|row| row.path().contains(&sidebar))
        .map(|row| row.label().unwrap().to_owned())
        .collect()
}
