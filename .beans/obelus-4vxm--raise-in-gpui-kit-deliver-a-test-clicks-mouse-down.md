---
# obelus-4vxm
title: 'Raise in gpui-kit: deliver a test click''s mouse-down and mouse-up in separate updates'
status: todo
type: task
priority: low
created_at: 2026-12-11T17:48:36Z
updated_at: 2026-12-11T17:48:36Z
---

Spawned by obelus-9bj8.

In gpui-kit 0.12.0, `TestWindowExt::click` (and `ScopedWindow::click`, `drag`, `drag_to`) dispatches mouse-down and mouse-up inside one `update`, so effects queued on mouse-down, including `window.defer` callbacks, flush only after mouse-up. The platform delivers each input event in its own update (`platform_window.on_input` in gpui's window.rs), so on a real machine they flush between the two. The difference reorders focus: in obelus, a press on a doc block makes the selectable text defer focusing its own handle, and the mouse-up click then focuses the new comment box. In the test harness the deferred focus runs last and takes focus from the comment box.

obelus works around this locally by dispatching `pointer_down` and `pointer_up` in separate updates: `click_block` in crates/obelus-app/tests/comment_on_doc.rs and `drag_over_line_numbers_one_move_per_update` in crates/obelus-app/tests/comment_on_diff.rs. Hand-written `pointer_down`/`pointer_up` pairs inside one `act` also batch (comment_on_diff.rs, reviewed_files.rs, file_tree.rs, review_diff.rs).

Proposed upstream change: flush effects between the events a test click or drag sends, matching the platform, and add an upstream test where a mouse-down handler defers a focus and the click handler focuses something else. Once a release (or the fork, docs/gpui-kit-fork.md) carries it, move obelus's local helpers back to `window.click`.

- [ ] Open the upstream change
- [ ] Move obelus's one-event-per-update helpers back to the gpui-kit click once it lands
