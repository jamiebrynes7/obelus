---
# obelus-5h5x
title: Render a doc's images inline
status: todo
type: task
priority: normal
created_at: 2026-12-05T18:45:17Z
updated_at: 2026-12-05T18:45:17Z
parent: obelus-mf3m
blocked_by:
    - obelus-3zeb
---

**Spec:** `docs/specs/2026-12-05-image-region-comments.md` — §App: inline images

## What to build

A reviewer opening a filed doc sees each local image where the doc places it, sized to fit its container, instead of only its alt text.

## Acceptance criteria

- [ ] A local image renders at min(container width, pixel width ÷ display scale factor), keeping its aspect ratio, and is never enlarged
- [ ] An image in a table cell is capped at the cell's width and does not widen the table
- [ ] Before its bytes arrive, the image holds a placeholder of its final size
- [ ] If `attachment` fails or the bytes don't decode, the placeholder shows the alt text and the error, and the rest of the doc stays readable and commentable
- [ ] A remote image still renders as its alt text
- [ ] The image's block keeps its block marker, and a block comment on it works as before
- [ ] UI scenarios render a doc with an inline image and one with an image in a table cell

## Notes

Sizing is a view-model calculation worth unit-testing across scale factors and container widths.
