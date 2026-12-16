---
# obelus-fiti
title: Let a split-view diff comment span both columns
status: todo
type: task
priority: low
created_at: 2026-12-03T12:25:01Z
updated_at: 2026-12-16T22:35:48Z
parent: obelus-255b
blocked_by:
    - obelus-1425
---

Spawned by obelus-aa0b.

In split view, gpui-component lays out each line annotation inside its own side's column (`line_extras`/`line_annotations` in gpui-component 0.11 `diff/mod.rs`), so an open comment on one side leaves an equally tall blank block in the other column. obelus-aa0b only shrank that gap (smaller type; the saved card's header wraps so its actions stay inside the card). Removing the gap needs the diff component to render a line annotation across the full split row, an upstream gpui-component/gpui-kit change.

## Todo
- [ ] Render diff comments full-width in split view once available

## Now done in obelus-diff

obelus is taking its own copy of the Diff component (docs/specs/2026-12-16-own-the-diff.md), so this change is made there, not upstream. This replaces any step here about waiting for, bumping or raising it in gpui-kit.

Notes moved from obelus-585p:

gpui-component lays out each line annotation inside its own side's column in split view, so an open comment on one side leaves an equally tall blank block in the other. Check whether a newer gpui-kit already renders a line annotation across the full split row; if not, raise it.
