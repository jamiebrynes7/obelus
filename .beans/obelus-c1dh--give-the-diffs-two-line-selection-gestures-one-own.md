---
# obelus-c1dh
title: Give the diff's two line-selection gestures one owner
status: completed
type: task
priority: normal
created_at: 2026-12-02T15:53:02Z
updated_at: 2026-12-02T20:20:46Z
---

Found by the ontological review of obelus-pnta.

Two gestures now select lines for a comment in a review diff: the line-number drag (gpui-kit's own, tracked by QueueWindow's closure-local `line_numbers_pressed` in `annotate_selections_of_the_open_diff`) and the start-comment marker drag (`MarkerSelection` inside `ReviewDiff`).

- The one-side rule lives in three places: `ReviewDiff`'s `_selection_kept_on_one_side` subscription, `LineAnchor::of`, and `MarkerSelection::extend_to`.
- "A selection gesture finished and should be annotated" has two owners.

Move line-number gesture tracking into `ReviewDiff` beside `MarkerSelection` so it owns both gestures and hands `QueueWindow` one signal.

## Todo
- [x] ReviewDiff owns both gestures' tracking
- [x] QueueWindow handles one selection-finished signal

## Summary of Changes

ReviewDiff now owns both line-selection gestures: the start-comment marker drag (MarkerSelection) and the line-number drag (new LineNumberSelection, replacing QueueWindow's closure-local flag). Both hand QueueWindow a finished selection as an Option<LineAnchor> built in one place (ReviewDiff::selected_anchor), and QueueWindow::annotate is the one handler. Marker gesture methods are named *_marker_selection, MarkerSelection gained abandon, and the line-number subscription ignores events from a diff that is no longer shown.
