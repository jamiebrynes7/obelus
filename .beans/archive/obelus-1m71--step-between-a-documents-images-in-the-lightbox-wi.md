---
# obelus-1m71
title: Step between a document's images in the lightbox with the arrow keys
status: completed
type: feature
priority: normal
created_at: 2026-12-09T16:40:03Z
updated_at: 2026-12-09T17:43:47Z
parent: obelus-fww2
---

From dogfooding: with an image open in the lightbox, Left and Right should move to the previous and next image in document order, without closing and reopening.

Today the lightbox opens one image (`ShownDoc::open_lightbox(block, image)`) and binds only Esc (`CloseLightbox` in `crates/obelus-app/src/ui/lightbox.rs`, under `QUEUE_WINDOW_CONTEXT`).

Document order is block order, then position within the block: a paragraph can carry several in-text images, and table cells can carry images.

Todo:
- [x] Previous/next lightbox actions bound to Left/Right while the lightbox is open; they replace the open lightbox with the neighbouring image's, keeping the focus to return to on close
- [x] Order the document's images by block, then by position within the block (in-text and standalone alike)
- [x] Stop at the first and last image (no wrap); skip images that have not loaded or have no attachment details, as opening one does
- [x] Arrow keys typing into a region comment move the caret, not the image; a region drag in progress is dropped on stepping
- [x] Tests: stepping forward and back in document order across blocks and within a paragraph, stopping at the ends, and leaving a focused comment's arrow keys alone
- [x] Spec: name the arrow keys in the lightbox's controls

## Summary of Changes

- Left/Right (`PreviousImage`/`NextImage`, bound in the queue window's context) step the open lightbox to the previous/next image in document order; with no lightbox open they propagate. A text input's own arrow bindings sit deeper, so a focused region comment keeps its caret keys.
- `MarkdownDoc::images_in_order` orders images by block, then position within the block (a table's from its cells, row by row).
- The lightbox records its place in that order (`in_doc_order`); each drawn image carries its own, so clicking a repeated image starts stepping from the copy clicked. `step_from` is index arithmetic that skips images that cannot open and stops at either end. A step builds a fresh lightbox (so a region drag in progress is dropped) and carries over the focus to return to and the pointer.
- `FindDirection` became the shared `StepDirection`, used by find and the lightbox.
- The image-region spec names the arrow keys.
- Follow-up: obelus-ipw8 (walk a doc's blocks and cells in one place).
