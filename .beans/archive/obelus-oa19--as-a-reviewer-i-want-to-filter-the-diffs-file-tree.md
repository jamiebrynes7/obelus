---
# obelus-oa19
title: As a reviewer, I want to filter the diff's file tree by name
status: completed
type: feature
priority: normal
created_at: 2026-12-03T20:57:18Z
updated_at: 2026-12-04T19:09:53Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

A large review's file tree (crates/obelus-app/src/ui/file_tree.rs, from obelus-vmg6) is slow to scan for one file. Add a filter field at the top of the tree that narrows it to files whose path matches what is typed. Folders on the way to a match stay visible.

Settle with the user while designing it:
- matching: substring or fuzzy, and whether it is case sensitive;
- whether the filter also hides non-matching files in the diff itself, or only in the tree;
- whether a keyboard shortcut focuses it;
- whether the filter text holds across diffs, like the column's width and hidden state do.

Update the spec's description of the file tree to match. Related: obelus-j6sv (long names in the tree) and obelus-epdr (one side-column concept).

## Acceptance
- [x] Typing in the filter narrows the tree to matching files, keeping their folders
- [x] Clearing the filter restores the whole tree
- [x] Selecting a filtered file still brings it into view in the diff
- [x] An empty result says nothing matches
- [x] The spec describes the filter
- [x] Tests and a UI scenario cover filtering

## Decisions (2026-12-04)
- Matching: substring of the whole path, case-insensitive.
- Scope: the filter narrows the tree only; the diff keeps every file.
- No keyboard shortcut for now.
- The filter text resets per diff (it lives with the review's diff, not the column).

## Summary of Changes

A filter field (gpui-component `Input`, cleanable, search icon) sits under the file tree top bar. Typing narrows the tree to files whose listed path contains the text, ignoring case; the tree is rebuilt through `file_tree_items`, so folders on the way to each match stay and every folder opens to show its matches. The diff keeps every file. The selected file stays selected while it still matches. An empty result shows "No files match".

The filter lives in `ui/file_filter.rs` (`FileFilter` matching, `FileFilterField` owning the input and the subscription that narrows the tree). `ReviewDiff` owns its field, so the filter starts empty for each diff; it is created lazily in `QueueWindow::render` because `InputState` needs a `Window`. Initial and filtered trees are built by the same function.

The spec describes the filter. Integration tests in `tests/file_tree.rs` cover narrowing, folder matching, clearing, the empty result, the diff left whole, selection kept, opening collapsed folders, selecting a filtered file, and the per-diff reset. New UI scenarios: `review-file-tree-filtered`, `review-file-tree-no-match`.
