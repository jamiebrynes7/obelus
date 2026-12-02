---
# obelus-hjan
title: Let ReviewDiff emit one selection-finished event
status: todo
type: task
created_at: 2026-12-02T20:20:46Z
updated_at: 2026-12-02T20:20:46Z
---

Spawned by obelus-c1dh (review suggestion).

After obelus-c1dh, `ReviewDiff` tracks both line-selection gestures and both yield an `Option<LineAnchor>` handled by `QueueWindow::annotate`, but `QueueWindow` still has two entry points: its own subscription to the shown `DiffState` (forwarded to `ReviewDiff::follow_line_number_selection`, filtered to the shown diff) and the marker's mouse-up listener. Make `ReviewDiff` (or a small entity it owns) subscribe to its own `DiffState` and emit a single selection-finished event that `QueueWindow` subscribes to once, dropping `annotating_selections_of` and the shown-diff filter, which no test currently pins.

## Todo
- [ ] ReviewDiff emits one selection-finished event for both gestures
- [ ] QueueWindow subscribes to it once
