---
# obelus-ipw8
title: Walk a doc's blocks and table cells in one place
status: completed
type: task
priority: normal
created_at: 2026-12-09T17:43:34Z
updated_at: 2026-12-13T16:47:48Z
---

Found by the ontological review of obelus-1m71. A doc is walked block, then table, then cells by hand in several places: `ShownDoc::new` (crates/obelus-app/src/ui/shown_doc.rs), `cell_spanning` (ui/annotation.rs), the renderer (ui/markdown.rs), and now `MarkdownDoc::images_in_order` (content/markdown.rs). Nothing names "the spots of a doc" once, so the image order used for lightbox stepping and the per-spot doc-order offsets `ShownDoc` hands to drawn images agree only by being written the same way twice.

Todo:
- [x] Name a doc's spots in one content-layer iterator and have each walk use it

## Summary of Changes

- `DocSpot` and `CellAt` move from `ui/annotation.rs` to `content/doc_ref.rs`, with `DocSpot` renamed `DocRef` (the user asked for "spot" to go: `SpotImages`, `SpotContent`, `annotate_spot` and the other `*_spot` names become `ImagesRef`, `ContentRef`, `annotate_ref` and so on), alongside the new `Referenced` (a block or a cell, with its `rendered` text and `images`).
- `MarkdownDoc::leaf_refs()` walks the doc once: each block, except a table, which is walked cell by cell, row-major. The name is "leaf" because the whole-table `DocRef::block(i)` is a valid ref that it never yields. `MarkdownDoc::resolve(DocRef)` is the reverse lookup.
- `images_in_order` and `ShownDoc::new`'s per-ref image offsets are both built from `leaf_refs()`, so lightbox stepping and drawn-image offsets agree by construction. `cell_spanning` expands `Block::leaf_refs` for blocks that take comments.
- `DocAnchor::of`, `excerpt`, `ShownDoc::content_at` and `ShownDoc::images_replace_text_at` resolve a ref through `resolve()`. The renderer stops passing a ref's images alongside it.
- The renderer's `table_grid` stays a row/column layout walk, because it pads rows to the table's width. It agrees with `ShownDoc` through equal `DocRef` keys rather than iteration order.
- Follow-up: obelus-w93t.
