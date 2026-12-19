use gpui_kit::base::TextSelectionHandle;
use gpui_kit::{App, TestAppContext};

use super::{
    DiffLinePosition, DiffLineRange, DiffSide,
    line_selection::{LineSelectionChange, LineSelectionState, TextSelectionActivity},
};

fn line(ix: usize) -> DiffLinePosition {
    DiffLinePosition::new("review.txt", DiffSide::Modified, ix)
}

fn line_selection_state(cx: &mut TestAppContext) -> (LineSelectionState, TextSelectionHandle) {
    cx.update(|cx| {
        let text_selection = TextSelectionHandle::new("", cx);
        (
            LineSelectionState::claiming(text_selection.clone()),
            text_selection,
        )
    })
}

fn gpui_kit_releases_the_claim(text_selection: &TextSelectionHandle, cx: &mut App) {
    text_selection.set_local_selection(false, cx);
}

#[gpui_kit::test]
fn selecting_lines_takes_the_claim(cx: &mut TestAppContext) {
    let (mut lines, text_selection) = line_selection_state(cx);
    cx.update(|cx| {
        assert!(!text_selection.has_local_selection(cx));
        let (range, change) = lines.select(line(4), line(2), cx);
        let expected = DiffLineRange::new("review.txt", DiffSide::Modified, 2, 4);
        assert_eq!(range, expected);
        assert_eq!(change, LineSelectionChange::Changed);
        assert_eq!(lines.range(), Some(&expected));
        assert_eq!(lines.anchor(), Some(&line(4)));
        assert_eq!(lines.cursor(), Some(&line(2)));
        assert!(text_selection.has_local_selection(cx));
        assert!(lines.holds_the_claim(cx));
        assert_eq!(
            lines.select(line(4), line(2), cx).1,
            LineSelectionChange::Unchanged
        );
    });
}

#[gpui_kit::test]
fn replacing_with_nothing_releases_the_claim(cx: &mut TestAppContext) {
    let (mut lines, text_selection) = line_selection_state(cx);
    cx.update(|cx| {
        lines.select(line(2), line(4), cx);
        assert_eq!(lines.replace(None, cx), LineSelectionChange::Changed);
        assert_eq!(lines.range(), None);
        assert_eq!(lines.anchor(), None);
        assert_eq!(lines.cursor(), None);
        assert!(!text_selection.has_local_selection(cx));
        assert_eq!(lines.replace(None, cx), LineSelectionChange::Unchanged);
    });
}

#[gpui_kit::test]
fn text_selection_activity_leaves_a_line_selection_that_holds_the_claim(cx: &mut TestAppContext) {
    let (mut lines, _) = line_selection_state(cx);
    cx.update(|cx| {
        lines.select(line(2), line(4), cx);
        for activity in [
            TextSelectionActivity::Selected,
            TextSelectionActivity::Cleared,
        ] {
            assert_eq!(
                lines.follow_text_selection_activity(activity, cx),
                LineSelectionChange::Unchanged
            );
            assert!(lines.range().is_some());
        }
    });
}

#[gpui_kit::test]
fn a_text_selection_drops_the_whole_line_selection_once_it_lost_the_claim(cx: &mut TestAppContext) {
    let (mut lines, text_selection) = line_selection_state(cx);
    cx.update(|cx| {
        lines.select(line(2), line(4), cx);
        gpui_kit_releases_the_claim(&text_selection, cx);
        assert_eq!(
            lines.follow_text_selection_activity(TextSelectionActivity::Selected, cx),
            LineSelectionChange::Changed
        );
        assert_eq!(lines.range(), None);
        assert_eq!(lines.anchor(), None);
        assert_eq!(lines.cursor(), None);
        assert_eq!(
            lines.follow_text_selection_activity(TextSelectionActivity::Selected, cx),
            LineSelectionChange::Unchanged
        );
    });
}

#[gpui_kit::test]
fn a_cleared_text_selection_drops_the_range_but_keeps_the_anchor_to_extend_from(
    cx: &mut TestAppContext,
) {
    let (mut lines, text_selection) = line_selection_state(cx);
    cx.update(|cx| {
        lines.select(line(2), line(4), cx);
        gpui_kit_releases_the_claim(&text_selection, cx);
        assert_eq!(
            lines.follow_text_selection_activity(TextSelectionActivity::Cleared, cx),
            LineSelectionChange::Changed
        );
        assert_eq!(lines.range(), None);
        assert_eq!(lines.anchor(), Some(&line(2)));
        assert_eq!(lines.cursor(), Some(&line(4)));
        assert_eq!(
            lines.follow_text_selection_activity(TextSelectionActivity::Cleared, cx),
            LineSelectionChange::Unchanged
        );
    });
}

#[gpui_kit::test]
fn other_text_selection_activity_leaves_the_line_selection(cx: &mut TestAppContext) {
    let (mut lines, text_selection) = line_selection_state(cx);
    cx.update(|cx| {
        lines.select(line(2), line(4), cx);
        gpui_kit_releases_the_claim(&text_selection, cx);
        assert_eq!(
            lines.follow_text_selection_activity(TextSelectionActivity::Other, cx),
            LineSelectionChange::Unchanged
        );
        assert!(lines.range().is_some());
    });
}
