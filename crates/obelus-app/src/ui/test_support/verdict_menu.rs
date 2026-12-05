use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, Window};
use obelus_protocol::Verdict;

use crate::ui::session_header::{DECIDE_ID, VERDICTS_ID};
use crate::ui::verdict::verdict_action;

pub fn choose_verdict(window: &mut Window, cx: &mut App, verdict: Verdict) {
    stage_verdict(window, cx, verdict);
    decide_with_staged_verdict(window, cx);
}

pub fn decide_with_staged_verdict(window: &mut Window, cx: &mut App) {
    window.click(DECIDE_ID, cx);
}

pub fn stage_verdict(window: &mut Window, cx: &mut App, verdict: Verdict) {
    open_verdict_menu(window, cx);
    pick_offered_verdict(window, cx, verdict);
}

pub fn open_verdict_menu(window: &mut Window, cx: &mut App) {
    window.within(VERDICTS_ID).click("popup", cx);
}

pub fn pick_offered_verdict(window: &mut Window, cx: &mut App, verdict: Verdict) {
    let mut menu = window.within("popup-menu");
    let label = verdict_action(verdict);
    let item = menu
        .find_by_label(label)
        .path()
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("the {label} menu item has no element path"));
    menu.click(item, cx);
}

pub fn is_verdict_staged(window: &Window, verdict: Verdict) -> bool {
    window
        .try_find(DECIDE_ID)
        .is_some_and(|decide| decide.label() == Some(verdict_action(verdict)))
}

pub fn is_verdict_menu_open(window: &mut Window) -> bool {
    window.within(VERDICTS_ID).try_find("popup-menu").is_some()
}
