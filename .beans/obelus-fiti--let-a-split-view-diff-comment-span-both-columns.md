---
# obelus-fiti
title: Let a split-view diff comment span both columns
status: todo
type: task
priority: low
created_at: 2026-12-03T12:25:01Z
updated_at: 2026-12-03T12:25:01Z
parent: obelus-255b
---

Spawned by obelus-aa0b.

In split view, gpui-component lays out each line annotation inside its own side's column (`line_extras`/`line_annotations` in gpui-component 0.11 `diff/mod.rs`), so an open comment on one side leaves an equally tall blank block in the other column. obelus-aa0b only shrank that gap (smaller type; the saved card's header wraps so its actions stay inside the card). Removing the gap needs the diff component to render a line annotation across the full split row, an upstream gpui-component/gpui-kit change.

## Todo
- [ ] Check whether a newer gpui-kit offers full-width split annotations; if not, raise it upstream
- [ ] Render diff comments full-width in split view once available
