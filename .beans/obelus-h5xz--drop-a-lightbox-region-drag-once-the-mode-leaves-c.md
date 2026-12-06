---
# obelus-h5xz
title: Drop a lightbox region drag once the mode leaves commenting
status: todo
type: task
priority: low
created_at: 2026-12-06T17:11:29Z
updated_at: 2026-12-06T17:11:29Z
parent: obelus-mf3m
---

Raised in the code review of obelus-t6xj (a suggestion).

If the lightbox's mode leaves Commenting while a region drag is under way (the draft starts sending, or the session is decided from the CLI), the Lightbox keeps its drawing: drag_to keeps extending it and the render still outlines it, while the cursor already shows the Pan tool. On release nothing is written, because annotate and reopen_lightboxed_region_at check decidable_session, so nothing is corrupted. But for the rest of that drag the outline and the cursor point at different tools.

- [ ] a region being drawn is dropped, or no longer shown, once the live mode stops offering the Region tool
- [ ] a test pins a drag across that change
