---
# obelus-r2mj
title: Share the diff's hover group and element ids instead of repeating strings
status: completed
type: task
priority: low
created_at: 2026-12-17T20:16:48Z
updated_at: 2026-12-19T18:27:30Z
parent: obelus-zkkb
---

Found in the concept review of obelus-idkd; just as true before it.

The hover group name `diff-line` is written in both obelus-diff and obelus-app. If either changes, the start-comment button stays invisible with no compile error. The row, gutter and source ids are likewise repeated in obelus-app's tests and UI scenarios.

## Acceptance criteria

- [x] obelus-diff exports the hover group name and obelus-app uses it
- [x] Tests and scenarios take the row, gutter and source ids from obelus-diff's test support

## Summary of Changes

- obelus-diff exports `LINE_HOVER_GROUP`; obelus-app's start-comment button hovers on it instead of repeating "diff-line".
- A crate-internal `element_ids` module in obelus-diff now holds every element id that tests key on: `diff_row_id`, `below_line_id`, `diff_file_id`, `pinned_header_id`, plus `gutter_id`, `line_number_id` and `source_id` behind `test-support`. A single `side_names` table holds the old/new words. The render code uses these functions, and `obelus_diff::test_support` re-exports them.
- obelus-app's tests and UI scenarios take those ids from `obelus_diff::test_support` and name sides with `DiffSide`, which replaces a test-local `Gutter` enum and the "old"/"new" strings. obelus-app's `START_COMMENT` and `COMMENT_ON_LINE_SELECTION` are re-exported through `obelus_app::test_support` and replace their literals.
- Follow-up obelus-059n: the hovered line is decided three ways (pre-existing).
