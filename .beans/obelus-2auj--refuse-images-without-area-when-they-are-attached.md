---
# obelus-2auj
title: Refuse images without area when they are attached
status: completed
type: task
priority: normal
created_at: 2026-12-06T09:30:02Z
updated_at: 2026-12-13T16:31:32Z
---

Spawned by obelus-akd7's ontological review. AttachmentDetails::Image accepts a 0 width or height, and inspect_image does not refuse one, so each consumer re-decides it:
- Lightbox::of refuses to open;
- the app's pixel_region_of returns None;
- PixelRegion::fits_within makes every region misfit.

Refuse zero dimensions where the attachment is inspected, so an attached image always has area, and drop the guards downstream.

## Acceptance criteria

- [x] attach rejects an image whose width or height is 0, as unusable_content (the spec's code for bytes that are not a usable image)
- [x] AttachmentDetails::Image carries NonZeroU32 dimensions, so a zero dimension cannot be decoded off the wire either
- [x] Lightbox::of and pixel_region_of no longer guard against zero dimensions

## Summary of Changes

- AttachmentDetails::Image carries NonZeroU32 width and height, on the wire and in obelusd's attachment manifest record, so a zero dimension cannot be decoded anywhere.
- inspect_image refuses a zero-area image with the new UnusableAttachment::WithoutArea; obelusd answers attach with unusable_content (the user picked this over the original malformed_request, matching the spec), and the CLI refuses the reference before filing.
- PixelRegion's width and height are NonZeroU32 too (user decision at review), with an infallible PixelRegion::new; TryFrom<[u32; 4]> stays the decoding path.
- obelus-app drops its zero guards: Lightbox::of returns Self, pixel_region_of/pixel_span always yield a region, drawn_image no longer clamps the height.
- The image-region spec records that dimensions are at least 1 and that a pre-rule manifest holding a 0 is unreadable, with no version bump (user accepted).
