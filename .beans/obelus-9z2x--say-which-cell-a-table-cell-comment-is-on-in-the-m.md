---
# obelus-9z2x
title: Say which cell a table-cell comment is on in the margin
status: completed
type: task
priority: normal
created_at: 2026-12-05T17:16:14Z
updated_at: 2026-12-08T21:42:18Z
parent: obelus-255b
---

Spawned by obelus-302v. A comment on one table cell sits in the margin with its table's comments, and its card (recorded or drafted) does not say which cell it is on; locating it frames the whole table. Show the cell (e.g. its row and header, or its text) on the card, or frame the cell when located.

## Summary of Changes

A margin card for a comment on one table cell now names that cell on its location line, as its column header and its row below the header (e.g. `Owner · row 2`, `Owner · header`, or `column 3 · row 1` under a blank header). This holds for drafted cards, unsaved and saved, and for recorded cards in a decided doc. Whole-block comments show no location line, as before, and unplaceable recorded comments keep their full file/line/column location.

- `DocAnchor::location(doc)` builds the label. `Table` now answers `row_place` (header vs body row N) and `column_name`, which replaces the bare `row == 0` checks in the table renderer.
- On both card kinds the location line carries the `annotation-location` test handle, and only when a location exists.
- Adds unit tests, gpui tests for drafted and recorded cards, and the `doc-table-cell-and-whole-table-commented` UI scenario.

Follow-up: obelus-jrze.
