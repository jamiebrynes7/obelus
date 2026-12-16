---
# obelus-vp94
title: Decide whether Esc closes an open find bar once focus has left its query
status: completed
type: task
priority: normal
created_at: 2026-12-16T12:16:12Z
updated_at: 2026-12-16T12:22:53Z
---

Spawned by obelus-acno's ontological review.

`CloseFind` is bound only in `FIND_BAR_CONTEXT` (crates/obelus-app/src/ui/find_bar.rs), while whether the find bar is open is state on `QueueWindow`. A click inside the window that does not suppress focus-on-mouse-down (document text, sidebar rows) moves focus to the window root's `track_focus`. Esc then no longer closes the open find bar. obelus-acno fixed only the image-click route. Browsers tie find-bar Esc to the find field too, so this may be intended.

- [x] Decide whether Esc should close an open find bar wherever focus is in the queue window
- [x] If so, make it

## Summary of Changes

Decided in obelus-acno's code review: yes, as applications typically do. Esc is now bound to `CloseFind` in the queue window context rather than the find bar's own context, and the window root handles `CloseFind`; the find bar's key context is gone. gpui tries every matching binding until one is handled, so Esc closes the find bar once nothing nearer takes it. An Unsaved annotation's binding sits in a deeper context, and `CloseLightbox` is bound after `CloseFind` and wins within the window context, so a lightbox open over the bar closes first. `escape_once_focus_has_left_the_find_query_closes_the_find_bar` covers the new route; the lightbox tests fail if the bind order is swapped. The spec's find bar paragraph says where Esc reaches it.
