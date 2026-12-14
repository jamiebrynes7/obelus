---
# obelus-5h5x
title: Render a doc's images inline
status: completed
type: task
priority: normal
created_at: 2026-12-05T18:45:17Z
updated_at: 2026-12-06T08:05:45Z
parent: obelus-mf3m
blocked_by:
    - obelus-3zeb
---

**Spec:** `docs/specs/2026-12-05-image-region-comments.md` — §App: inline images

## What to build

A reviewer opening a filed doc sees each local image where the doc places it, sized to fit its container, instead of only its alt text.

## Acceptance criteria

- [x] A local image renders at min(container width, pixel width ÷ display scale factor), keeping its aspect ratio, and is never enlarged
- [x] An image in a table cell is capped at the cell's width and does not widen the table
- [x] Before its bytes arrive, the image holds a placeholder of its final size
- [x] If `attachment` fails or the bytes don't decode, the placeholder shows the alt text and the error, and the rest of the doc stays readable and commentable
- [x] A remote image still renders as its alt text
- [x] The image's block keeps its block marker, and a block comment on it works as before
- [x] UI scenarios render a doc with an inline image and one with an image in a table cell

## Notes

Sizing is a view-model calculation worth unit-testing across scale factors and container widths.

## Summary of Changes

A paragraph or table cell made up only of images, every one an attachment of the session, now draws them instead of their alt text: at pixel width ÷ scale factor, capped to the container, keeping the aspect ratio, aligned with its column in a table. A placeholder of the final size holds the space while the bytes load (`attachment` call per image, decoded off the main thread); a failed fetch or undecodable bytes leave the placeholder showing the alt text and the error. Any image not drawn (remote, mixed into text, or in a session filed before attachments) renders as its escaped alt text — before this change every image rendered as blank space. Whether a spot shows text or images is decided once in `ShownDoc` and read through `content_at`. obelus-protocol now shares `ImageDefinitions` (reference resolution) and `ImageEncoding` (supported formats) with the app. Follow-ups: obelus-4c3l (images mixed into text), obelus-ga45 (hardening image loading).
