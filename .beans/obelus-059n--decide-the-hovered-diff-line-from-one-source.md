---
# obelus-059n
title: Decide the hovered diff line from one source
status: todo
type: task
priority: low
created_at: 2026-12-19T16:34:16Z
updated_at: 2026-12-19T16:34:16Z
parent: obelus-zkkb
---

Found in the concept review of obelus-r2mj; just as true before it.

Three things decide which diff line is hovered, each from its own evidence:

- obelus-diff's painted `LineHover` uses the pointer within `visible_row` (`crates/obelus-diff/src/painted_row.rs`).
- obelus-app's `line_selection_gestures.hovered_line()` decides which start-comment marker exists (`crates/obelus-app/src/ui/diff.rs`).
- gpui group hover over the whole row bounds (`LINE_HOVER_GROUP`) sets that marker's opacity.

They can disagree wherever `visible_row` is narrower than the row bounds, e.g. under the pinned file header.

## Acceptance criteria

- [ ] One definition of the hovered line drives the painted hover, the start-comment marker and its visibility
- [ ] A test covers a line partly under the pinned file header
