---
# obelus-c1dh
title: Give the diff's two line-selection gestures one owner
status: todo
type: task
created_at: 2026-12-02T15:53:02Z
updated_at: 2026-12-02T15:53:02Z
---

Found by the ontological review of obelus-pnta.

Two gestures now select lines for a comment in a review diff: the line-number drag (gpui-kit's own, tracked by QueueWindow's closure-local `line_numbers_pressed` in `annotate_selections_of_the_open_diff`) and the start-comment marker drag (`MarkerSelection` inside `ReviewDiff`).

- The one-side rule lives in three places: `ReviewDiff`'s `_selection_kept_on_one_side` subscription, `LineAnchor::of`, and `MarkerSelection::extend_to`.
- "A selection gesture finished and should be annotated" has two owners.

Move line-number gesture tracking into `ReviewDiff` beside `MarkerSelection` so it owns both gestures and hands `QueueWindow` one signal.

## Todo
- [ ] ReviewDiff owns both gestures' tracking
- [ ] QueueWindow handles one selection-finished signal
