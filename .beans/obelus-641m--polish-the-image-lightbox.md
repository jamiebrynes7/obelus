---
# obelus-641m
title: Polish the image lightbox
status: todo
type: task
priority: low
created_at: 2026-12-06T08:38:55Z
updated_at: 2026-12-06T08:38:55Z
---

Spawned by obelus-a9ks review suggestions, deferred:

- [ ] Keep panning when a drag leaves the lightbox viewport (a window-level drag listener while panning), rather than stopping until the pointer returns
- [ ] Test that a table cell holding only an image opens the lightbox, and that its padding still takes a cell comment
- [ ] Integration test that a decided session's lightbox offers only zoom and pan (unit-tested on `Lightbox` today)
- [ ] Confirm the stage canvas's `window.refresh()` on changed bounds cannot loop under sub-pixel layout jitter during a resize
- [ ] Name in the spec what "the image's block keeps its block marker" means: the "Comment on the whole image" margin button
