---
# obelus-wu1g
title: Make the diff's start-comment button reachable from the keyboard
status: completed
type: task
priority: normal
created_at: 2026-12-02T15:59:39Z
updated_at: 2026-12-15T17:58:45Z
---

Deferred from the code review of obelus-pnta.

The hover "+" that starts a comment on a diff line (`start_comment_button` in crates/obelus-app/src/ui/diff.rs) has `Role::Button` and a side-aware label, but it can't take focus or be activated from the keyboard. It also stays in the accessibility tree at opacity 0 on the last hovered row after the pointer leaves the diff.

## Todo
- [x] The start-comment button can be focused and activated from the keyboard
- [x] An invisible marker is not announced as a control

## Summary of Changes

A keyboard line selection in the diff (shift-up/down or select-all, which gpui-kit ends with SelectionEnded and no press) now offers a "comment on selection" button on the selection's last line. The button is visible, is a Tab stop with a focus ring, and is labelled with the range (e.g. "Comment on new lines 1 to 3"). Enter, Space or a click on it comments on the whole selection. It stays put while the pointer moves, and goes away when the selection changes, a pointer gesture starts, or it is used.

The hover "+" is now removed once the pointer leaves the diff's lines, for a file header, a comment card or outside the diff, instead of staying in the accessibility tree at opacity 0. gpui delivers per-row hover changes in reverse paint order, so a row's "left" doesn't say which row was left. `SelectionGestures` therefore collects each dispatch's line-hover changes and settles them in a deferred step: it withdraws the "+" only when a line was left and none was entered.

`LineNumberSelection::follow` now reports how a selection ended (a line-number drag, or unpressed), so the keyboard path and the line-number path use one decision. `SelectionGestures` keeps the hovered line and the keyboard selection as two separate pieces of state.

At the user's review, the gesture code's "marker" vocabulary was renamed to the view's "start-comment": `MarkerSelection` became `StartCommentDrag` (start_comment_drag.rs), `move_marker_to` became `hover_line`, the `*_marker_selection` methods became `drag_from_start_comment` / `finish_start_comment_drag` / `abandon_start_comment_drag`, and `no_line_keeps_the_marker_lane` became `no_line_keeps_the_start_comment_lane`. Only gpui-kit's own `DiffGutterMarker` keeps the word.
