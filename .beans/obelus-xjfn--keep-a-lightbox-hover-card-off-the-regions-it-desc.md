---
# obelus-xjfn
title: Keep a lightbox hover card off the regions it describes
status: completed
type: task
priority: low
created_at: 2026-12-06T12:46:59Z
updated_at: 2026-12-06T16:55:08Z
parent: obelus-mf3m
---

Raised in code review of obelus-qah8.

card_origin clamps a region card onto the stage. A recorded region that is wide, or zoomed until it fills the stage, gets its hover card placed over the region under the pointer, hiding what the comment is about; it can also cover a neighbouring region's outline. A stationary pointer also keeps a hover card up after a zoom moves its region away, until the next mouse move.

- [x] a hover card is placed above or below its region when there is no room beside it
- [x] a zoom or pan clears hover state for regions no longer under the pointer
- [x] a region card prefers a placement that covers no other shown region

## Summary of Changes

- card_origin places a region card beside its region (right, then left), else below, else above; when nothing fits it takes the roomier of above and below, clamped to the stage. This applies to every region card, drafted or recorded.
- The lightbox owns "which recorded region is under the pointer": it stores the pointer (from press, drag and viewport mouse moves, cleared when the viewport loses hover) and derives the shown hover card from geometry each render (innermost region wins). A zoom or pan under a still pointer therefore drops a card whose region moved away and shows one whose region moved in. This replaces per-outline on_hover, whose state went stale until the next mouse move. One function (recorded_in) builds the recorded regions for both the render and the window's notify check.
- New UI scenario lightbox-with-a-saved-region-across-the-image.
- A card takes the first fitting spot that covers no outlined region (its own included); when none is clear it keeps the first fitting spot.
