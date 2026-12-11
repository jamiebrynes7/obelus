---
# obelus-qjqs
title: Make the review-file-tree-file-selected UI scenario render again
status: todo
type: bug
created_at: 2026-12-11T18:06:22Z
updated_at: 2026-12-11T18:06:22Z
---

The ui-scenarios example's `review-file-tree-file-selected` scenario fails on main (checked at 25268bf, light and dark): it times out with "timed out waiting until the diff and its file tree are shown" before anything renders, so there is no render of a selected file-tree row. Found while implementing obelus-vfsy, which changed the selected-row colour and wanted to see it.

## Acceptance criteria

- [ ] `direnv exec . cargo run -q -p obelus-app --example ui-scenarios -- review-file-tree-file-selected --out <dir>` writes a PNG in light and dark.
