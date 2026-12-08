---
# obelus-pri1
title: Prefill Cmd+F with the selected text
status: completed
type: feature
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-08T21:20:51Z
parent: obelus-255b
---

From the e2e pass. If text is selected when Cmd+F is pressed, open find with the selection as the query.

## Summary of Changes

Cmd+F now opens find with the window's selected text as the query when that selection is one non-blank line (a final line ending is dropped, so a whole selected diff line works). Multi-line or blank selections leave the previous query. A selection used as the query is cleared, so it cannot later overwrite a query the user typed when find reopens. The prefill goes through `replace_all` so Cmd+Z restores the previous query. `without_final_line_ending` moved out of `annotation.rs` into `ui/line_ending.rs`, shared by comment quotes and the find prefill. Covered by unit tests for `query_from_selection` and integration tests in `tests/find.rs`.
