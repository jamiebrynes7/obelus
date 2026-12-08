---
# obelus-e3wv
title: Decide Esc in an annotation comment in one place across surfaces
status: completed
type: task
priority: normal
created_at: 2026-12-08T21:22:30Z
updated_at: 2026-12-08T21:57:58Z
parent: obelus-255b
---

Spawned by obelus-yp4x's ontology review.

Esc in a focused comment box is decided by three handlers in two files. In `AnnotationCard`, the textarea's `Escape` action discards a fresh blank draft. In the lightbox, `LeaveRegionComment` (bound in `LightboxRegionCard`) moves focus out of a region comment, and `CloseLightbox` closes the lightbox. As a result, Esc in a comment with text leaves the box in the lightbox but stays in it in the diff and doc margins.

- [x] Decide whether Esc in a comment with text should leave the box on every surface, or only in the lightbox (decided: leave it on every surface)
- [x] Fold the decision into one annotation-card action bound in a card key context, replacing `LeaveRegionComment`
- [x] Document Esc in annotation comment boxes in the spec

## Summary of Changes

Esc in an Unsaved annotation now behaves the same on every surface: a diff or doc margin, or a region card in the image lightbox. One `LeaveAnnotationComment` action, bound to escape in an `UnsavedAnnotationCard` key context on the card, is handled by `QueueWindow::leave_annotation_comment` (renamed from `discard_fresh_blank_annotation`). A fresh blank comment is discarded through `cancel_annotation`, as before. Any other comment keeps its text Unsaved and gives focus back to the window. The textarea's own Escape still runs first and only propagates when it has nothing of its own to dismiss. `LeaveRegionComment` and the `LightboxRegionCard` context are gone. In the lightbox, a second Esc still closes it. The spec documents this. Diff, doc and lightbox tests pin that typing after Esc no longer reaches the box. Follow-up: obelus-u211.
