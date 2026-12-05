---
# obelus-a9ks
title: Open an image in a lightbox to zoom and pan
status: todo
type: task
priority: normal
created_at: 2026-12-05T18:45:17Z
updated_at: 2026-12-05T18:45:17Z
parent: obelus-mf3m
blocked_by:
    - obelus-5h5x
---

**Spec:** `docs/specs/2026-12-05-image-region-comments.md` — §App: lightbox

## What to build

Clicking an inline image opens it in a lightbox over the content pane, fitted to it. The reviewer can zoom and pan to inspect detail.

## Acceptance criteria

- [ ] Clicking an inline image opens the lightbox with that image fitted to the content pane
- [ ] A top bar holds zoom, pan and region tools. Zoom and pan change the view of the image
- [ ] Esc or clicking outside the image closes the lightbox
- [ ] A UI scenario renders the lightbox open on an image

## Notes

The region tool's behaviour lands in the next ticket. Here it only needs to exist in the bar.
