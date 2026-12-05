use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, Window};
use obelus_protocol::Verdict;

pub use crate::ui::listed_sessions::{listed_pending_groups, listed_row, listed_titles};
use crate::ui::verdict_action;

pub fn choose_verdict(window: &mut Window, cx: &mut App, verdict: Verdict) {
    stage_verdict(window, cx, verdict);
    window.click("decide", cx);
}

pub fn stage_verdict(window: &mut Window, cx: &mut App, verdict: Verdict) {
    window.within("verdicts").click("popup", cx);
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
