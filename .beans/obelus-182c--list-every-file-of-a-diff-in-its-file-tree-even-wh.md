---
# obelus-182c
title: List every file of a diff in its file tree, even when two paths collapse to one
status: todo
type: bug
priority: normal
created_at: 2026-12-09T16:41:15Z
updated_at: 2026-12-09T16:41:28Z
parent: obelus-fww2
---

Found reviewing obelus-vn5f. The file tree keys a file by its last path component within a folder, after dropping empty components, so a patch carrying a repeated path, or two paths that differ only by doubled slashes (`a/b.rs` and `a//b.rs`), shows one tree row for two diff files. The diff and `file_paths` keep every file. Since obelus-vn5f, a file the tree does not list is laid out after every listed file. The spec only says that progress counts distinct paths. Decide how the tree lists such files (one row per diff file, keyed by the whole path) and pin it with a test.

Related: obelus-msfm decides whether a file of a review is a path or a patch entry (the delete-and-re-add case); settle this one consistently with it.
