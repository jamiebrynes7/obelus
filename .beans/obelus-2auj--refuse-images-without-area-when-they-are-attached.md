---
# obelus-2auj
title: Refuse images without area when they are attached
status: todo
type: task
created_at: 2026-12-06T09:30:02Z
updated_at: 2026-12-06T09:30:02Z
---

Spawned by obelus-akd7's ontological review. AttachmentDetails::Image accepts a 0 width or height, and inspect_image does not refuse one, so each consumer re-decides it:
- Lightbox::of refuses to open;
- the app's pixel_region_of returns None;
- PixelRegion::fits_within makes every region misfit.

Refuse zero dimensions where the attachment is inspected, so an attached image always has area, and drop the guards downstream.

## Acceptance criteria

- [ ] attach rejects an image whose width or height is 0, as malformed_request
- [ ] Lightbox::of and pixel_region_of no longer guard against zero dimensions
