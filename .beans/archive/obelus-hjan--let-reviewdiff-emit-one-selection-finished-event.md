---
# obelus-hjan
title: Let ReviewDiff emit one selection-finished event
status: completed
type: task
priority: normal
created_at: 2026-12-02T20:20:46Z
updated_at: 2026-12-15T15:17:20Z
---

Spawned by obelus-c1dh (review suggestion).

After obelus-c1dh, `ReviewDiff` tracks both line-selection gestures and both yield an `Option<LineAnchor>` handled by `QueueWindow::annotate`, but `QueueWindow` still has two entry points: its own subscription to the shown `DiffState` (forwarded to `ReviewDiff::follow_line_number_selection`, filtered to the shown diff) and the marker's mouse-up listener. Make `ReviewDiff` (or a small entity it owns) subscribe to its own `DiffState` and emit a single selection-finished event that `QueueWindow` subscribes to once, dropping `annotating_selections_of` and the shown-diff filter, which no test currently pins.

## Todo
- [x] ReviewDiff emits one selection-finished event for both gestures
- [x] QueueWindow subscribes to it once

## Summary of Changes

Moved the diff's two line-selection gestures (marker drag from the start-comment button, line-number drag) into a new `SelectionGestures` entity owned by `ReviewDiff`. It subscribes to its own `DiffState`, emits one `LinesSelected(LineAnchor)` for either gesture, and notifies when the start-comment marker moves. The mouse inputs talk to it directly. `QueueWindow` follows it once per `ReviewDiff` (an observe to redraw, a subscription to annotate), held on the `ReviewDiff` so they drop with it. That removes `annotating_selections_of`, the shown-diff entity-id filter, `hover_diff_line` and the marker start/finish/abandon entry points. Unit tests pin one event per release for both gestures, the split-mode restart across sides, and redrawing only on a marker line change.
