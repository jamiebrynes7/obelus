---
# obelus-e3wv
title: Decide Esc in an annotation comment in one place across surfaces
status: todo
type: task
created_at: 2026-12-08T21:22:30Z
updated_at: 2026-12-08T21:22:30Z
parent: obelus-255b
---

Spawned by obelus-yp4x's ontology review.

Esc in a focused comment box is decided by three handlers in two files. In `AnnotationCard`, the textarea's `Escape` action discards a fresh blank draft. In the lightbox, `LeaveRegionComment` (bound in `LightboxRegionCard`) moves focus out of a region comment, and `CloseLightbox` closes the lightbox. As a result, Esc in a comment with text leaves the box in the lightbox but stays in it in the diff and doc margins.

- [ ] Decide whether Esc in a comment with text should leave the box on every surface, or only in the lightbox
- [ ] Fold the decision into one annotation-card action bound in a card key context, replacing `LeaveRegionComment`
- [ ] Document Esc in annotation comment boxes in the spec
