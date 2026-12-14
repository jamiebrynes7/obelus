---
# obelus-h5xz
title: Drop a lightbox region drag once the mode leaves commenting
status: completed
type: task
priority: low
created_at: 2026-12-06T17:11:29Z
updated_at: 2026-12-06T17:27:49Z
parent: obelus-mf3m
---

Raised in the code review of obelus-t6xj (a suggestion).

If the lightbox's mode leaves Commenting while a region drag is under way (the draft starts sending, or the session is decided from the CLI), the Lightbox keeps its drawing: drag_to keeps extending it and the render still outlines it, while the cursor already shows the Pan tool. On release nothing is written, because annotate and reopen_lightboxed_region_at check decidable_session, so nothing is corrupted. But for the rest of that drag the outline and the cursor point at different tools.

- [x] a region being drawn is dropped, or no longer shown, once the live mode stops offering the Region tool
- [x] a test pins a drag across that change

## Summary of Changes

A drag under way in the lightbox now resolves against the live mode the way the chosen tool does, rather than dropping eagerly. `Lightbox::live_drawing(mode)` and `live_panning_from(mode)` count a stored region drag or pan only while the live mode's tool is Region or Pan respectively. Render, `drag_to`, `release` and the cursor all read them, and `QueueWindow` passes the live mode to `drag_to` and `release`.

- While the draft is sending, the outline is hidden and the drag does not pan. Releasing records nothing and clears the drag.
- `drag_to` keeps the hidden drag's far corner on the pointer. If a failed send returns the mode to Commenting before release, the outline comes back where the pointer is, not at a stale corner.
- A pan under way no longer moves the image once the mode swaps Pan for Region (the reverse case, raised in code review).

Tests: unit tests in lightbox.rs, plus a QueueWindow test that presses, drags, begins sending, and checks that the outline is gone and release records nothing.
