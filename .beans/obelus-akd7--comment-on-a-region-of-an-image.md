---
# obelus-akd7
title: Comment on a region of an image
status: todo
type: task
priority: normal
created_at: 2026-12-05T18:45:17Z
updated_at: 2026-12-06T08:38:55Z
parent: obelus-mf3m
blocked_by:
    - obelus-a9ks
---

**Spec:** `docs/specs/2026-12-05-image-region-comments.md` — §Anchor, §App: lightbox, §App: inline images (region outlines)

## What to build

In a pending session, a reviewer marks a rectangle on an image in the lightbox and comments on it. The comment joins the decision draft as a doc annotation, and the agent receives it with the region in image pixels.

## Acceptance criteria

- [ ] The lightbox opens with the region tool selected. Dragging draws a rectangle clamped to the image, and releasing opens a comment box beside it
- [ ] Saving adds an annotation card in the doc margin beside the image's block, and outlines the region on the inline image and in the lightbox
- [ ] Clicking a region in the lightbox edits its comment. Editing or deleting the card in the margin is reflected in the lightbox
- [ ] Deciding records `{file, lines, image, region: [x, y, width, height], quote, comment}`, where region is in the source image's pixels whatever its drawn size and quote is the image's markdown. `obelus wait` prints it
- [ ] obelusd answers with `malformed_request` a `decide` whose image anchor is on a review, names an image that isn't one of the session's attachments, extends past the image, or has a zero width or height
- [ ] The anchor's wire shape rejects `image` without `region` (or the reverse), either without `file`/`lines`, and either combined with `columns`
- [ ] A UI scenario renders the lightbox with a drawn region and its comment

## Notes

Mapping a drag at any zoom level to a clamped pixel region is view-model logic worth unit-testing.

## Notes from obelus-a9ks

- `Lightbox` already holds the `DocSpot` it was opened from (block, or cell for a table image), unread until this bean: build the region anchor's `file`/`lines` from it, not from a lookup by image name (one image can appear in several blocks).
- `ZoomedView` maps fitted-image fractions forward only; the region tool needs the inverse (pointer → image fraction → image pixels) and the clamp to the image's bounds. Put it on `ZoomedView`/`Lightbox`, beside the forward mapping.
