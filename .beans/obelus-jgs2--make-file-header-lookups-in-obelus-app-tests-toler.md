---
# obelus-jgs2
title: Make file-header lookups in obelus-app tests tolerate the pinned header
status: todo
type: task
priority: normal
created_at: 2026-12-04T19:47:38Z
updated_at: 2026-12-04T19:47:46Z
---

Spawned by obelus-m442.

gpui-kit 0.12 pins a file's header over the diff while that file's content is at the viewport top, so the `Collapse <path>` button can appear twice: inline and pinned. `try_find_by_label` asserts at most one match and panics as ambiguous. Tests and scenarios still use `try_find_by_label("Collapse <path>")` as their signal that a file's diff is shown. They pass today only because none of them scrolls into a header row:

- tests/done_view.rs (config.rs check)
- tests/file_tree.rs
- tests/review_diff.rs
- tests/review_description.rs
- examples/ui-scenarios/scenarios/{diff,review_description,file_tree}.rs

obelus-m442 also introduced two other signals, `Diff for <path>` and gutter line labels, so the question "is this file's diff shown" now has three answers.

## Todo
- [ ] Pick one presence signal (e.g. a shared `file_header_shown` built on `find_all_by_label`; note `Diff for <path>` labels the whole diff and exists only for single-file diffs) and move every presence check to it
- [ ] Keep header bounds / line labels only for scroll-position checks
