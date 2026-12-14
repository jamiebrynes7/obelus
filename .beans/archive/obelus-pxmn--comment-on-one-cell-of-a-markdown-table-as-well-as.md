---
# obelus-pxmn
title: Comment on one cell of a markdown table, as well as the whole table
status: completed
type: task
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T17:16:19Z
parent: obelus-302v
---

A reviewer should be able to select a single table cell for annotation, while selecting the whole table still works.

## Summary of Changes

A table cell can be commented on alone, and the whole table still can. The annotate anchor gains an optional `columns: [first, last]` (protocol `FileSpan`/`ColumnRange`, stored by obelusd); a cell anchors its row line narrowed to its text's character columns, quoting the cell. The app draws a top-level table as a grid of cells (keeping alignment, padding short rows); clicking a cell comments on it, and a table icon at the table's right edge comments on the whole table. Find reaches cell text.
