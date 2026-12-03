---
# obelus-vmg6
title: As a reviewer, I want a diff review to show its file tree and title
status: completed
type: feature
priority: normal
created_at: 2026-12-02T11:51:40Z
updated_at: 2026-12-03T10:07:44Z
parent: obelus-255b
blocked_by:
    - obelus-tdx5
---

Raised in the end-to-end review of session ob-as7ec3 on 2026-12-02 (review of #47-#49).

While a diff is open, a file-tree column sits at the left of the diff, under the session header, listing the review's files (selecting a file scrolls the diff to it). The queue sidebar is unchanged. The header already carries the review title and the unified/split toggle (obelus-tdx5).

Design revised with the user on 2026-12-03: an earlier draft swapped the queue sidebar for the tree and added a back action to the header; that is replaced by the independent column below, so no back action is needed.

## Acceptance
- [x] Opening a diff shows a file-tree column at the left of the diff, under the header
- [x] Selecting a file in the tree brings it into view
- [x] The column has an icon button in its own top bar that hides it to a thin strip, and the strip's button expands it again
- [x] The column can be resized by dragging its edge
- [x] The queue sidebar is unchanged while a diff is open

## Summary of Changes

- A file-tree column (`ui/file_tree.rs`) now sits at the left of an open diff, under the session header, listing the review's files in their folders (folders first, then files, each by name; built in `ui/file_tree_items.rs`).
- Clicking a file scrolls the diff to it; `ReviewDiff` also observes the tree's selection, so moving it with the keyboard scrolls the diff too.
- A « button in the column's top bar hides it to a strip whose button brings it back; dragging its trailing edge resizes it between 160px and 480px. Both hold across diffs (`QueueWindow::file_tree_column`).
- The design changed with the user mid-bean: the tree is its own column rather than replacing the queue sidebar, so there is no back action. The spec's Review section describes the column.
- Tests: `tests/file_tree.rs` (listing, click and keyboard scroll, hide/show across diffs, resize bounds) and unit tests for the tree's shape. UI scenarios: `review-file-tree`, `review-file-tree-file-selected`, `review-file-tree-hidden`.
- Follow-ups: obelus-epdr (one side-column concept for sidebar and file tree), obelus-oxam (diff squeezed by a wide tree in a narrow window).
