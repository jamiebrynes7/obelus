---
# obelus-acno
title: Let Esc close the find bar after a lightbox opened over it closes
status: completed
type: bug
priority: normal
created_at: 2026-12-16T11:49:22Z
updated_at: 2026-12-16T12:16:12Z
---

Spawned by obelus-u211's keystroke tests.

Clicking an image while the find bar is open moves focus to the queue window before `open_lightbox` records where focus should return. Closing the lightbox then hands focus back to the window, not the find query. With focus outside `FIND_BAR_CONTEXT`, Esc reaches only `CloseLightbox`, which has nothing to close and propagates. The find bar stays open until the user clicks back into it. `escape_in_a_lightbox_opened_over_the_find_bar_closes_only_the_lightbox` in `crates/obelus-app/src/ui/window.rs` reproduces the setup.

- [x] After a lightbox opened over the open find bar closes, Esc closes the find bar

## Summary of Changes

The image frame in `drawn_image.rs` now calls `window.prevent_default()` on left mouse down (`keep_focus_for_the_lightbox_to_return_to`). That stops the queue window root's `track_focus` from taking focus before `open_lightbox` records where focus should return. Focus now goes back to whatever had it before the click, whether that is the find query or a comment editor. Two keystroke tests in `window.rs` pin this: Esc closes the find bar once the lightbox has closed, and a lightbox opened while writing a comment hands focus back to that comment.
