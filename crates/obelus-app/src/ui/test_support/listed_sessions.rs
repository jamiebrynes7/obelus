use gpui_kit::test::{ElementSnapshot, TestQueryExt, TestWindowExt};
use gpui_kit::{ElementId, Role, Window};

use crate::queue::read_state::ReadState;
use crate::ui::read_state::{READ_MARKER_ID, UNREAD_LABEL_SUFFIX, UNREAD_MARKER_ID};
pub use crate::ui::sidebar::session_row_id;
use crate::ui::sidebar::{GROUP_ID_PREFIX, SIDEBAR_ID};

struct ListedRow {
    element: ElementSnapshot,
    title: String,
    read: Option<ReadState>,
}

pub fn listed_titles(window: &Window) -> Vec<String> {
    listed_rows(window)
        .into_iter()
        .map(|row| row.title)
        .collect()
}

pub fn listed_unread_titles(window: &Window) -> Vec<String> {
    titles_marked(window, ReadState::Unread)
}

pub fn listed_read_titles(window: &Window) -> Vec<String> {
    titles_marked(window, ReadState::Read)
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
                .filter(|row| row.element.path().starts_with(group.path()))
                .map(|row| row.title.clone())
                .collect();
            (label(&group), titles)
        })
        .collect()
}

pub fn listed_row(window: &Window, title: &str) -> ElementId {
    let mut matches: Vec<_> = listed_rows(window)
        .into_iter()
        .filter(|row| row.title == title)
        .collect();
    assert!(
        matches.len() <= 1,
        "{} sidebar rows are titled {title:?}",
        matches.len()
    );
    matches
        .pop()
        .and_then(|row| row.element.path().last().cloned())
        .unwrap_or_else(|| panic!("no sidebar row is titled {title:?}"))
}

fn titles_marked(window: &Window, read: ReadState) -> Vec<String> {
    listed_rows(window)
        .into_iter()
        .filter(|row| row.read == Some(read))
        .map(|row| row.title)
        .collect()
}

fn listed_rows(window: &Window) -> Vec<ListedRow> {
    let unread_markers = window.find_all(UNREAD_MARKER_ID);
    let read_markers = window.find_all(READ_MARKER_ID);
    within_sidebar(window, Role::ListItem)
        .into_iter()
        .map(|element| {
            let holds = |markers: &[ElementSnapshot]| {
                markers
                    .iter()
                    .any(|marker| marker.path().starts_with(element.path()))
            };
            let read = if holds(&unread_markers) {
                Some(ReadState::Unread)
            } else if holds(&read_markers) {
                Some(ReadState::Read)
            } else {
                None
            };
            let label = label(&element);
            let title = if read == Some(ReadState::Unread) {
                label
                    .strip_suffix(UNREAD_LABEL_SUFFIX)
                    .unwrap_or_else(|| panic!("the unread row {label:?} is not labelled unread"))
                    .to_owned()
            } else {
                label
            };
            ListedRow {
                element,
                title,
                read,
            }
        })
        .collect()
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
