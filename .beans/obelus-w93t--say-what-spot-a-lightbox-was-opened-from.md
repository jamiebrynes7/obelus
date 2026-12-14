---
# obelus-w93t
title: Say what a lightbox was opened from
status: todo
type: task
priority: normal
created_at: 2026-12-13T16:44:20Z
updated_at: 2026-12-14T15:56:03Z
---

Found by the ontological review of obelus-ipw8. `MarkdownDoc::images_in_order` yields a bare block index, and the lightbox and `DocAnchor::on_image_region` anchor a table cell's image at its block, while obelus-akd7 says `Lightbox` holds the `DocRef` it was opened from (block, or cell for a table image). Either the bean text or the code is stale about what a lightbox's ref is.

Todo:
- [ ] Decide whether a lightbox is anchored at a cell or its block, and make the code and obelus-akd7 agree
- [ ] Have `images_in_order` yield the image's `DocRef` rather than a bare block index, if the cell is what a lightbox holds
- [ ] An image-region comment on a table cell's image is anchored at the table block, and `excerpt` (ui/excerpt.rs) looks the image up in the table block's own `images`, which hold none of its cells' images, so the excerpt falls back to the raw image name instead of its alt text
