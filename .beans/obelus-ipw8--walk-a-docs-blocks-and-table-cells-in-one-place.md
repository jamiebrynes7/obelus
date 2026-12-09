---
# obelus-ipw8
title: Walk a doc's blocks and table cells in one place
status: todo
type: task
created_at: 2026-12-09T17:43:34Z
updated_at: 2026-12-09T17:43:34Z
---

Found by the ontological review of obelus-1m71. A doc is walked block, then table, then cells by hand in several places: `ShownDoc::new` (crates/obelus-app/src/ui/shown_doc.rs), `cell_spanning` (ui/annotation.rs), the renderer (ui/markdown.rs), and now `MarkdownDoc::images_in_order` (content/markdown.rs). Nothing names "the spots of a doc" once, so the image order used for lightbox stepping and the per-spot doc-order offsets `ShownDoc` hands to drawn images agree only by being written the same way twice.

Todo:
- [ ] Name a doc's spots in one content-layer iterator and have each walk use it
