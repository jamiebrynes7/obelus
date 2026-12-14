---
# obelus-182c
title: List every file of a diff in its file tree, even when two paths collapse to one
status: completed
type: bug
priority: normal
created_at: 2026-12-09T16:41:15Z
updated_at: 2026-12-09T17:16:50Z
parent: obelus-fww2
---

Found reviewing obelus-vn5f. The file tree keys a file by its last path component within a folder, after dropping empty components, so a patch carrying a repeated path, or two paths that differ only by doubled slashes (`a/b.rs` and `a//b.rs`), shows one tree row for two diff files. The diff and `file_paths` keep every file. Since obelus-vn5f, a file the tree does not list is laid out after every listed file. The spec only says that progress counts distinct paths. Decide how the tree lists such files (one row per diff file, keyed by the whole path) and pin it with a test.

Related: obelus-msfm decides whether a file of a review is a path or a patch entry (the delete-and-re-add case); settle this one consistently with it.

## Summary of Changes

The file tree keys a file by its name and whole path, so every distinct path the patch carries gets its own row: `a/b.rs` and `a//b.rs` now list as two rows, ordered by whole path, and a path with no named component (`//`, `""`) is a root row named by its raw path. A path the patch repeats still gets one row, which keeps the tree on obelus-msfm's current "a file is a distinct path" side, and the diff shows that path's files together at its row's place. Because the tree now covers every path, the diff's tree ordering indexes it directly and the "file the tree does not list" fallback is gone; a test pins that every distinct path, including hostile ones, is listed exactly once. The spec says how the tree lists such paths. Follow-ups: obelus-9d4s (two rows can share a label), obelus-5oc5 (pre-existing: a path ending in '/' can share an id with a folder).
