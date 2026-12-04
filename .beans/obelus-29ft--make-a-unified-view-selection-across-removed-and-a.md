---
# obelus-29ft
title: Make a unified-view selection across removed and added lines look better
status: todo
type: task
created_at: 2026-12-04T21:42:13Z
updated_at: 2026-12-04T21:42:13Z
---

Spawned by obelus-ph8c (user acceptance note on the diff-lines-commented-across-sides render).

A unified-view line selection that spans removed and added lines (obelus-ph8c) is drawn with gpui-kit's plain selection fill across every row and the gutter. It works, but reads as a heavy block of blue over the change colours. Make it more visually pleasing, e.g. keep the removed/added tint visible under the selection or mark the selection with a lighter fill or edge.

Render `diff-lines-commented-across-sides` before and after.

- [ ] The selection across sides reads clearly without hiding which lines were removed or added
