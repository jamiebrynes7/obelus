---
# obelus-7fhi
title: Escape in a lightbox region comment leaves the comment, not the lightbox
status: completed
type: task
priority: normal
created_at: 2026-12-06T09:30:02Z
updated_at: 2026-12-06T12:21:56Z
parent: obelus-mf3m
---

Spawned by obelus-akd7's code review. Escape is bound to CloseLightbox in the queue window context. Pressed while typing a region comment, it closes the whole lightbox, and the unsaved card jumps to the margin.

## Acceptance criteria

- [x] Escape while a region comment box has focus cancels or leaves the comment, and the lightbox stays open
- [x] Escape with nothing focused inside the lightbox still closes it
- [x] An integration test pins both

## Summary of Changes

Escape inside a lightbox region card now leaves the comment: a LeaveRegionComment action, bound to escape in a LightboxRegionCard key context on the card, moves focus back to the queue window. The draft stays unsaved and the lightbox stays open; a second Escape, with nothing focused in the card, closes the lightbox as before. Leaving was chosen over cancelling so Escape never discards typed text. close_find shares the new QueueWindow::focus_window. An integration test pins both presses and that the typed comment survives to the decision.
