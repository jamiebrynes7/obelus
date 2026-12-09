use gpui_kit::test::{ElementSnapshot, TestQueryExt};
use gpui_kit::{ElementId, Role, Window};

use crate::ui::sidebar::{GROUP_ID_PREFIX, SIDEBAR_ID};

pub fn listed_titles(window: &Window) -> Vec<String> {
    listed_rows(window).iter().map(label).collect()
}

pub fn sidebar_statuses(window: &Window) -> Vec<String> {
    within_sidebar(window, Role::Status)
        .iter()
        .filter(|status| status.visible())
        .map(label)
        .collect()
}

pub fn listed_pending_groups(window: &Window) -> Vec<(String, Vec<String>)> {
    let rows = listed_rows(window);
    within_sidebar(window, Role::List)
        .into_iter()
        .filter(is_session_group)
        .map(|group| {
            let titles = rows
                .iter()
                .filter(|row| row.path().starts_with(group.path()))
                .map(label)
                .collect();
            (label(&group), titles)
        })
        .collect()
}

pub fn listed_row(window: &Window, title: &str) -> ElementId {
    let mut matches: Vec<_> = listed_rows(window)
        .into_iter()
        .filter(|row| row.label() == Some(title))
        .collect();
    assert!(
        matches.len() <= 1,
        "{} sidebar rows are labelled {title:?}",
        matches.len()
    );
    matches
        .pop()
        .and_then(|row| row.path().last().cloned())
        .unwrap_or_else(|| panic!("no sidebar row is labelled {title:?}"))
}

fn listed_rows(window: &Window) -> Vec<ElementSnapshot> {
    within_sidebar(window, Role::ListItem)
}

fn within_sidebar(window: &Window, role: Role) -> Vec<ElementSnapshot> {
    let sidebar = ElementId::from(SIDEBAR_ID);
    window
        .find_all_by_role(role)
        .into_iter()
        .filter(|element| element.path().contains(&sidebar))
        .collect()
}

fn is_session_group(list: &ElementSnapshot) -> bool {
    matches!(
        list.path().last(),
        Some(ElementId::Name(name)) if name.starts_with(GROUP_ID_PREFIX)
    )
}

fn label(element: &ElementSnapshot) -> String {
    element
        .label()
        .unwrap_or_else(|| panic!("the sidebar element {:?} has no label", element.path()))
        .to_owned()
}
