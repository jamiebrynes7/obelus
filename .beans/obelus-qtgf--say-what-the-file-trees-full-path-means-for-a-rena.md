---
# obelus-qtgf
title: Say what the file tree's full path means for a renamed file
status: todo
type: task
priority: low
created_at: 2026-12-03T21:42:11Z
updated_at: 2026-12-03T21:42:11Z
parent: obelus-255b
---

Spawned by obelus-j6sv's ontological review.

The file tree's hover tooltip (obelus-j6sv) shows a row's full path from `DiffFile::path()`: the new path, or the old one for a deleted file. The diff's file header shows a rename as `old → new`, and annotations pick a path per side (`path_on` in `crates/obelus-app/src/ui/annotation.rs`). So for a renamed file, hovering the tree row shows `new/path.rs` while the header beside it reads `old/path.rs → new/path.rs`.

## Todo
- [ ] Decide whether the tree shows where files are after the change (and state that in a test), or show `old → new` in the tooltip for renamed files
- [ ] Cover a renamed file in the file tree tests
