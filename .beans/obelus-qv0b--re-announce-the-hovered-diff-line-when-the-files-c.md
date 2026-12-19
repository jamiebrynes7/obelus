---
# obelus-qv0b
title: Re-announce the hovered diff line when the files change under a still pointer
status: todo
type: bug
priority: low
created_at: 2026-12-19T23:20:16Z
updated_at: 2026-12-19T23:20:16Z
parent: obelus-zkkb
---

Found in obelus-059n's code review; just as true before it.

`LineInput::follow_hover` (`crates/obelus-diff/src/code_layer.rs`) calls `on_line_hover` only when the hovered `LineId` (file index, side, row) changes. If the diff's files change but the same `LineId` sits under a still pointer, obelus-app keeps the old `DiffLinePosition` and the start-comment "+" is missing until the pointer moves.

## Acceptance criteria

- [ ] After the files change under a still pointer, the start-comment button offers the line now under it
- [ ] A test covers it
