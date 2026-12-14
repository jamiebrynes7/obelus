---
# obelus-qjqs
title: Make the review-file-tree-file-selected UI scenario render again
status: completed
type: bug
priority: normal
created_at: 2026-12-11T18:06:22Z
updated_at: 2026-12-13T16:26:12Z
---

The ui-scenarios example's `review-file-tree-file-selected` scenario fails on main (checked at 25268bf, light and dark): it times out with "timed out waiting until the diff and its file tree are shown" before anything renders, so there is no render of a selected file-tree row. Found while implementing obelus-vfsy, which changed the selected-row colour and wanted to see it.

## Acceptance criteria

- [x] `direnv exec . cargo run -q -p obelus-app --example ui-scenarios -- review-file-tree-file-selected --out <dir>` writes a PNG in light and dark.

## Summary of Changes

f79ada0 laid out a diff's files in the file tree's order. The diff list is virtualized, so the scenario's waits on socket.rs's header (now pushed off-screen by the 40-line bind_error.rs) and on README.md's header position (README.md is now last) could never hold. `review_files` now takes the first file in tree order to wait for, as `open_review_of` in scenarios/diff.rs does. The selected-file scenario now checks that README.md's header is out of view before the click and shown after it. `split-diff-files-reviewed` had the same cause: diff-file 0 is now the reviewed, collapsed connect.rs. It now looks into the first file left unreviewed, with the index taken from the list of reviewed leading files. All 83 scenarios render in light; the file-tree ones also render in dark.
