---
# obelus-oa19
title: As a reviewer, I want to filter the diff's file tree by name
status: todo
type: feature
priority: normal
created_at: 2026-12-03T20:57:18Z
updated_at: 2026-12-03T20:57:18Z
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
- [ ] Typing in the filter narrows the tree to matching files, keeping their folders
- [ ] Clearing the filter restores the whole tree
- [ ] Selecting a filtered file still brings it into view in the diff
- [ ] An empty result says nothing matches
- [ ] The spec describes the filter
- [ ] Tests and a UI scenario cover filtering
