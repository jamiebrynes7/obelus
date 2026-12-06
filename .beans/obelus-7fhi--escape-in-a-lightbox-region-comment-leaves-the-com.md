---
# obelus-7fhi
title: Escape in a lightbox region comment leaves the comment, not the lightbox
status: todo
type: task
created_at: 2026-12-06T09:30:02Z
updated_at: 2026-12-06T09:30:02Z
parent: obelus-mf3m
---

Spawned by obelus-akd7's code review. Escape is bound to CloseLightbox in the queue window context. Pressed while typing a region comment, it closes the whole lightbox, and the unsaved card jumps to the margin.

## Acceptance criteria

- [ ] Escape while a region comment box has focus cancels or leaves the comment, and the lightbox stays open
- [ ] Escape with nothing focused inside the lightbox still closes it
- [ ] An integration test pins both
