---
# obelus-akd7
title: Comment on a region of an image
status: completed
type: task
priority: normal
created_at: 2026-12-05T18:45:17Z
updated_at: 2026-12-06T09:30:10Z
parent: obelus-mf3m
blocked_by:
    - obelus-a9ks
---

**Spec:** `docs/specs/2026-12-05-image-region-comments.md` — §Anchor, §App: lightbox, §App: inline images (region outlines)

## What to build

In a pending session, a reviewer marks a rectangle on an image in the lightbox and comments on it. The comment joins the decision draft as a doc annotation, and the agent receives it with the region in image pixels.

## Acceptance criteria

- [x] The lightbox opens with the region tool selected. Dragging draws a rectangle clamped to the image, and releasing opens a comment box beside it
- [x] Saving adds an annotation card in the doc margin beside the image's block, and outlines the region on the inline image and in the lightbox
- [x] Clicking a region in the lightbox edits its comment. Editing or deleting the card in the margin is reflected in the lightbox
- [x] Deciding records `{file, lines, image, region: [x, y, width, height], quote, comment}`, where region is in the source image's pixels whatever its drawn size and quote is the image's markdown. `obelus wait` prints it
- [x] obelusd answers with `malformed_request` a `decide` whose image anchor is on a review, names an image that isn't one of the session's attachments, extends past the image, or has a zero width or height
- [x] The anchor's wire shape rejects `image` without `region` (or the reverse), either without `file`/`lines`, and either combined with `columns`
- [x] A UI scenario renders the lightbox with a drawn region and its comment

## Notes

Mapping a drag at any zoom level to a clamped pixel region is view-model logic worth unit-testing.

## Notes from obelus-a9ks

- `Lightbox` already holds the `DocSpot` it was opened from (block, or cell for a table image), unread until this bean: build the region anchor's `file`/`lines` from it, not from a lookup by image name (one image can appear in several blocks).
- `ZoomedView` maps fitted-image fractions forward only; the region tool needs the inverse (pointer → image fraction → image pixels) and the clamp to the image's bounds. Put it on `ZoomedView`/`Lightbox`, beside the forward mapping.

## Summary of Changes

- **protocol:** `PixelRegion` and `ImageRegion` added. A `FileSpan` now narrows its lines to columns or to an image region, never both. The wire shape `{file, lines, image, region}` rejects a half pair, a pair without file/lines, a pair with columns, and a region without area. `Anchor::fit` refuses an image that isn't attached and a region that extends past the image.
- **obelusd:** `decide` fits image regions against the session's attachments. The decision record format moves to v3 with an image region, and v2 records still read.
- **app:**
  - The lightbox's region tool turns a drag, clamped to the image at any zoom, into a region in the source image's pixels. A drag shorter than 4px counts as a click.
  - Releasing opens the region's comment beside it in the lightbox.
  - Outlines are drawn in the lightbox and on the inline image.
  - Clicking an outline edits that region's comment.
  - While the lightbox shows the image, its region cards appear there instead of in the margin.
  - The quote is the image's markdown, from `DocImage.source`.
  - A region's image is identified by (block, image name), in one predicate, `region_on`.
- **Tests and scenarios:** a CLI test of `obelus wait`, daemon tests for every malformed case, and app integration tests from drawing a region to the decision JSON. Three new UI scenarios.
- **Follow-ups:** obelus-2auj (refuse images without area when attached), obelus-7fhi (Escape in a region comment), obelus-ga55 (region card placement).
