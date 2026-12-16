---
# obelus-acno
title: Let Esc close the find bar after a lightbox opened over it closes
status: todo
type: bug
created_at: 2026-12-16T11:49:22Z
updated_at: 2026-12-16T11:49:22Z
---

Spawned by obelus-u211's keystroke tests.

Clicking an image while the find bar is open moves focus to the queue window before `open_lightbox` records where focus should return. Closing the lightbox then hands focus back to the window, not the find query. With focus outside `FIND_BAR_CONTEXT`, Esc reaches only `CloseLightbox`, which has nothing to close and propagates. The find bar stays open until the user clicks back into it. `escape_in_a_lightbox_opened_over_the_find_bar_closes_only_the_lightbox` in `crates/obelus-app/src/ui/window.rs` reproduces the setup.

- [ ] After a lightbox opened over the open find bar closes, Esc closes the find bar
