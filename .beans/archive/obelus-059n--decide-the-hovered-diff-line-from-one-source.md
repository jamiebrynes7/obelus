---
# obelus-059n
title: Decide the hovered diff line from one source
status: completed
type: task
priority: low
created_at: 2026-12-19T16:34:16Z
updated_at: 2026-12-19T23:20:26Z
parent: obelus-zkkb
---

Found in the concept review of obelus-r2mj; just as true before it.

Three things decide which diff line is hovered, each from its own evidence:

- obelus-diff's painted `LineHover` uses the pointer within `visible_row` (`crates/obelus-diff/src/painted_row.rs`).
- obelus-app's `line_selection_gestures.hovered_line()` decides which start-comment marker exists (`crates/obelus-app/src/ui/diff.rs`).
- gpui group hover over the whole row bounds (`LINE_HOVER_GROUP`) sets that marker's opacity.

They can disagree wherever `visible_row` is narrower than the row bounds, e.g. under the pinned file header.

## Acceptance criteria

- [x] One definition of the hovered line drives the painted hover, the start-comment marker and its visibility
- [x] A test covers a line partly under the pinned file header

## Summary of Changes

The painted `LineHover` in obelus-diff is now the only definition of the hovered line. It drives the gutter highlight and number recolour, and through `on_line_hover` and `LineSelectionGestures::hovered_line()` it decides where the start-comment marker exists. The marker is now visible whenever it exists: the `.opacity(0.).group_hover(LINE_HOVER_GROUP, ..)` on the start-comment button is gone, along with `LINE_HOVER_GROUP`, its export and the `.group()` on the row overlay.

A correction to the description above: `visible_row` is only the row clipped to the list's content mask, which does not exclude the pinned header. What keeps a covered part of a row from being hovered is the pinned header occluding the CodeLayer hitbox (`block_mouse_except_scroll`). gpui group hover is hitbox-based too, so in a steady state the three already agreed. The disagreement was in how many deciders there were, not in a visible bug.

`comment_on_diff` gains a test that scrolls a long file until a line sits partly under the pinned header. It checks that the shown part offers a comment on that line and the covered part offers none. To measure the pinned header, its bar is now observable to tests, and `whole_comment_in_view` shares the same `pinned_header_bottom` helper. Until now that helper's `file-header` lookup never matched and silently fell back to the top of the diff.

Follow-ups: obelus-955m (reserve the marker lane without the placeholder marker), obelus-flbx, obelus-qv0b.
