---
# obelus-ga55
title: Keep a lightbox region card on screen and beside its region
status: completed
type: task
priority: normal
created_at: 2026-12-06T09:30:02Z
updated_at: 2026-12-06T12:33:33Z
parent: obelus-mf3m
---

Spawned by obelus-akd7's code review. card_origin reserves a fixed 160px at the bottom of the stage, so a card being edited near the bottom can be clipped by the viewport. When zoom or pan moves a region out of view, its card is clamped to the stage edge and floats beside nothing.

## Acceptance criteria

- [x] A card on a region near the bottom of the stage is shown whole
- [x] A card whose region is out of view is hidden, or otherwise kept visibly attached to its region
- [x] card_origin tests cover a region outside the stage

## Summary of Changes

card_origin now clamps a lightbox region card by its measured height instead of a fixed 160px reserve: a canvas in each card records its rendered height in Lightbox::measured_card_heights (the same pattern the stage uses), with REGION_CARD_UNMEASURED_HEIGHT for the first frame. A saved card whose region is out of view (OffStage::Hide) is hidden. An unsaved card (OffStage::KeepOnStage) stays clamped on the stage: hiding it would leave focus in an unrendered textarea and send Escape to CloseLightbox. Unit tests cover regions outside the stage on every side, partly in view, and cards taller than the stage. Two UI scenarios pin a saved card near the bottom (shown whole) and a region zoomed out of view (card hidden).
