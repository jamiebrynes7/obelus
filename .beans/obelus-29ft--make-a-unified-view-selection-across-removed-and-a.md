---
# obelus-29ft
title: Show lines picked in a diff with a light fill and a left edge
status: todo
type: task
priority: normal
created_at: 2026-12-04T21:42:13Z
updated_at: 2026-12-16T21:20:42Z
blocked_by:
    - obelus-wnuy
---

Spawned by obelus-ph8c (user acceptance note on the diff-lines-commented-across-sides render).

A unified-view line selection that spans removed and added lines (obelus-ph8c) is drawn with gpui-kit's plain selection fill across every row and the gutter. It works, but reads as a heavy block of blue over the change colours. Make it more visually pleasing, e.g. keep the removed/added tint visible under the selection or mark the selection with a lighter fill or edge.

Render `diff-lines-commented-across-sides` before and after.

## Widened on 2026-12-16

Raised again by the user while scrapping obelus-88u7: every line selection in the review diff, on one side or across both, is a solid blue block. It should look more polished, like GitHub's.

Look chosen by the user: a translucent fill over the selected rows, with the red/green tint and word-level highlights showing through, plus a solid accent edge down the left of the selected rows. The colours come from the palette. obelus-wnuy adds the option this needs to gpui-kit.

- [ ] Selected lines show the fill and left edge, in unified and split views, light and dark
- [ ] The selection reads clearly without hiding which lines were removed or added, or their word-level highlights
- [ ] It looks the same for a start-comment drag, a line-number drag and a keyboard selection
- [ ] Before/after renders of `diff-lines-being-picked`, `diff-lines-selected-from-the-keyboard` and `diff-lines-commented-across-sides`, plus a split-view selection, in light and dark
