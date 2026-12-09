---
# obelus-9d4s
title: Tell apart file tree rows whose paths share a name in one folder
status: todo
type: bug
priority: low
created_at: 2026-12-09T17:16:44Z
updated_at: 2026-12-09T17:16:44Z
---

Spawned by obelus-182c (user chose to defer at its review). `a/b.rs` and `a//b.rs` now get a tree row each, but both are labelled "b.rs" visibly and for VoiceOver; only the hover tooltip shows the whole path. A path with no named component (`""`) gets a blank row. Decide how such rows are labelled (e.g. whole path on collision, placeholder for a blank name) and pin it in file_tree_items.rs tests.
