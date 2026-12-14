---
# obelus-a9ks
title: Open an image in a lightbox to zoom and pan
status: completed
type: task
priority: normal
created_at: 2026-12-05T18:45:17Z
updated_at: 2026-12-06T08:39:03Z
parent: obelus-mf3m
blocked_by:
    - obelus-5h5x
---

**Spec:** `docs/specs/2026-12-05-image-region-comments.md` — §App: lightbox

## What to build

Clicking an inline image opens it in a lightbox over the content pane, fitted to it. The reviewer can zoom and pan to inspect detail.

## Acceptance criteria

- [x] Clicking an inline image opens the lightbox with that image fitted to the content pane
- [x] A top bar holds zoom, pan and region tools. Zoom and pan change the view of the image
- [x] Esc or clicking outside the image closes the lightbox
- [x] A UI scenario renders the lightbox open on an image

## Notes

The region tool's behaviour lands in the next ticket. Here it only needs to exist in the bar.

## Summary of Changes

Clicking a drawn doc image opens it in a lightbox over the content pane, fitted as large as the pane allows at its aspect ratio. A top bar holds zoom (click ×2 around the point, ⌥-click ÷2, fitted..×16), pan (drag a zoomed image, never uncovering its fitted rect) and region (inert until obelus-akd7; selected first on a pending session, absent on a decided one). Esc, the close button or a press beside the image closes it and returns focus to where it was; deciding, revealing an unsaved comment or opening find close it too. Since the image click now opens the lightbox, a drawn-image block is treated like a table: no block click or hover outline, and a "Comment on the whole image" margin button (generalised from the table's). `ZoomedView` holds the pure zoom/pan model; `Lightbox` (on `ShownDoc`) holds the spot, decoded image, mode, tool and recorded stage bounds. Follow-up: obelus-641m.
