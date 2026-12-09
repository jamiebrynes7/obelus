---
# obelus-1m71
title: Step between a document's images in the lightbox with the arrow keys
status: todo
type: feature
created_at: 2026-12-09T16:40:03Z
updated_at: 2026-12-09T16:40:03Z
parent: obelus-fww2
---

From dogfooding: with an image open in the lightbox, Left and Right should move to the previous and next image in document order, without closing and reopening.

Today the lightbox opens one image (`ShownDoc::open_lightbox(block, image)`) and binds only Esc (`CloseLightbox` in `crates/obelus-app/src/ui/lightbox.rs`, under `QUEUE_WINDOW_CONTEXT`).

Document order is block order, then position within the block: a paragraph can carry several in-text images, and table cells can carry images.

Todo:
- [ ] Previous/next lightbox actions bound to Left/Right while the lightbox is open; they replace the open lightbox with the neighbouring image's, keeping the focus to return to on close
- [ ] Order the document's images by block, then by position within the block (in-text and standalone alike)
- [ ] Stop at the first and last image (no wrap); skip images that have not loaded or have no attachment details, as opening one does
- [ ] Arrow keys typing into a region comment move the caret, not the image; a region drag in progress is dropped on stepping
- [ ] Tests: stepping forward and back in document order across blocks and within a paragraph, stopping at the ends, and leaving a focused comment's arrow keys alone
- [ ] Spec: name the arrow keys in the lightbox's controls
