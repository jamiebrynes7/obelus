---
# obelus-vp94
title: Decide whether Esc closes an open find bar once focus has left its query
status: draft
type: task
created_at: 2026-12-16T12:16:12Z
updated_at: 2026-12-16T12:16:12Z
---

Spawned by obelus-acno's ontological review.

`CloseFind` is bound only in `FIND_BAR_CONTEXT` (crates/obelus-app/src/ui/find_bar.rs), while whether the find bar is open is state on `QueueWindow`. A click inside the window that does not suppress focus-on-mouse-down (document text, sidebar rows) moves focus to the window root's `track_focus`. Esc then no longer closes the open find bar. obelus-acno fixed only the image-click route. Browsers tie find-bar Esc to the find field too, so this may be intended.

- [ ] Decide whether Esc should close an open find bar wherever focus is in the queue window
- [ ] If so, make it
