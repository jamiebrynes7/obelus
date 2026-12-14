---
# obelus-qah8
title: Show a decided session's image regions
status: completed
type: task
priority: normal
created_at: 2026-12-05T18:45:17Z
updated_at: 2026-12-06T12:47:28Z
parent: obelus-mf3m
blocked_by:
    - obelus-akd7
---

**Spec:** `docs/specs/2026-12-05-image-region-comments.md` — §App: lightbox (decided session), §App: inline images

## What to build

A reviewer reopening a decided session sees where its region comments were, on the inline images and in a read-only lightbox.

## Acceptance criteria

- [x] Inline images in a decided session outline the recorded decision's regions
- [x] The lightbox in a decided session offers only zoom and pan, outlines the recorded regions, and shows a region's comment on hover
- [x] No region can be drawn or edited in a decided session
- [x] A UI scenario renders a decided session with image regions

## Summary of Changes

recorded_regions (ui/image_regions.rs) locates a recorded decision's image-region annotations by their DocAnchor. markdown.rs outlines them on a decided doc's inline images. The lightbox builds its regions from either the draft or the recorded decision (RegionComment::{Drafted, Recorded}), outlines recorded regions, and shows a hovered one's comment through region_card, which is now shared with drafted cards. Hover state is an entry-ordered list, so leaving an inner region shows the outer one's comment again. As with drafts, a recorded comment shown in the lightbox is left out of the margin. A decided session's lightbox was already zoom-and-pan only (LightboxMode::Reading). Covered by an integration test, unit tests and two UI scenarios. Follow-ups: obelus-xjfn, obelus-t6xj.
