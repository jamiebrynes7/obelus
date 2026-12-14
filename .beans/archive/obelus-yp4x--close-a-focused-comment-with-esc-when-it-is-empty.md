---
# obelus-yp4x
title: Close a focused comment with Esc when it is empty
status: completed
type: feature
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-08T21:21:01Z
parent: obelus-255b
---

From the e2e pass. Pressing Esc in a focused comment editor that has no text should close (discard) that comment. A non-empty comment should not be discarded by Esc.

## Summary of Changes

Esc in a focused comment box now discards a new comment that is still blank (whitespace counts as blank). The unsaved `AnnotationCard` listens for the textarea's own `Escape` action and calls `QueueWindow::discard_fresh_blank_annotation`. Any other comment lets Esc propagate: one with text, or a reopened saved comment that was cleared, which the spec treats as unsaved work. In the lightbox that still reaches `LeaveRegionComment` and then `CloseLightbox`. Esc discards through `cancel_annotation`, and that path now moves focus back to the window, so Cancel and Esc leave focus in the same place. There are tests for the diff, doc and lightbox surfaces, including that text and reopened-cleared comments survive Esc.
