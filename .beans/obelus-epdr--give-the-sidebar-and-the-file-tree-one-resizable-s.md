---
# obelus-epdr
title: Give the sidebar and the file tree one resizable side-column concept
status: todo
type: task
priority: low
created_at: 2026-12-03T10:03:59Z
updated_at: 2026-12-20T10:20:32Z
parent: obelus-255b
---

Spawned by obelus-vmg6's ontological review.

The resizable side-column pattern now exists twice: `FileTreeWidth` / `FileTreeEdgeDrag` in `crates/obelus-app/src/ui/file_tree.rs` copy `SidebarWidth` / `SidebarEdgeDrag` in `sidebar.rs` (only the bounds differ), along with the drag-move wiring and clamp tests. They are also stored differently: the file tree's state is one `FileTreeColumn { hidden, width }`, the sidebar's is loose `sidebar_hidden` / `sidebar_width` fields on `QueueWindow`.

Their lifetimes differ on purpose: the sidebar's hidden flag resets when the open session closes, the file tree's holds for the window's life (spec: both hold across diffs).

## Todo
- [ ] Extract a shared bounded-width side column (width bounds + edge drag) used by both
- [ ] Store both columns' state in the same shape
- [ ] Keep each column's lifetime rule, stated in types or tests


## Update (2026-12-20)

This is covered by obelus-mpsl (one `ColumnWidth` / `Column` / `EdgeDrag<T>` for every resizable column) under the code-organization epic obelus-04d3. Complete this with it.
