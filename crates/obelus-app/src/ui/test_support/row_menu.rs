use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, Role, Window};

use crate::ui::test_support::listed_sessions::listed_row;

const POPUP_MENU_ID: &str = "popup-menu";

pub fn open_row_menu(window: &mut Window, cx: &mut App, title: &str) {
    let row = listed_row(window, title);
    window.right_click(row, cx);
}

pub fn row_menu_items(window: &mut Window) -> Vec<String> {
    window
        .within(POPUP_MENU_ID)
        .find_all_by_role(Role::MenuItem)
        .iter()
        .filter_map(|item| item.label().map(str::to_owned))
        .collect()
}

pub fn is_row_menu_open(window: &mut Window) -> bool {
    window.try_find(POPUP_MENU_ID).is_some()
}

pub fn pick_row_menu_item(window: &mut Window, cx: &mut App, label: &str) {
    let mut menu = window.within(POPUP_MENU_ID);
    let item = menu
        .find_by_label(label)
        .path()
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("the {label} menu item has no element path"));
    menu.click(item, cx);
}
