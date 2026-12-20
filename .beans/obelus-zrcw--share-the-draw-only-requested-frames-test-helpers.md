---
# obelus-zrcw
title: Share the draw-only-requested-frames test helpers across obelus-app UI tests
status: todo
type: task
priority: low
created_at: 2026-12-09T17:19:36Z
updated_at: 2026-12-20T10:20:32Z
parent: obelus-04d3
---

Spawned by obelus-n6j9. Every obelus-app integration test's wait_until/act calls window.render_frame, which forces a refresh and hides any bug where a redraw is requested during drawing and dropped (the cause of obelus-n6j9). image_lightbox.rs now has click_then_leave_undrawn and draw_only_the_frames_the_window_asks_for, which only draw the frames the window asks for. Move them to a shared test-support module, so other tests of measuring or revealing UI (doc_rows bring_into_view, table of contents) can guard against the same failure.

- [ ] Move the two helpers into shared test support
- [ ] Cover DocRows::bring_into_view's redraw with them


## Update (2026-12-20)

This lands with obelus-ai8q (shared obelus-app test support) under epic obelus-04d3.
