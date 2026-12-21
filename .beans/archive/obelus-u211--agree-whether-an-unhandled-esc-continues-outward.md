---
# obelus-u211
title: Agree whether an unhandled Esc continues outward
status: completed
type: task
priority: normal
created_at: 2026-12-08T21:55:25Z
updated_at: 2026-12-16T11:43:37Z
---

Spawned by obelus-e3wv's ontology review.

`QueueWindow::close_lightbox` propagates Esc with `cx.propagate()` when no lightbox is open (`crates/obelus-app/src/ui/window.rs`), while `close_find` returns without propagating when the find bar is closed. The two disagree on whether an Esc they do not handle continues outward. Nothing depends on it today.

- [x] Pick one rule for an Esc handler with nothing to close, and apply it to both

## Summary of Changes

The rule: an Esc handler with nothing to close propagates, so the key continues outward. `close_find` now follows it the way `close_lightbox` already did. Each one is the action handler over a `dismiss_* -> bool` that does the closing. The close buttons and the find test now call `dismiss_find` / `dismiss_lightbox` directly, so only key dispatch reaches the propagating handlers. Two keystroke tests drive Esc through real key dispatch: Esc in the find query closes the find bar, and Esc in a lightbox opened over the find bar closes only the lightbox. They are the suite's first keystroke tests. Writing them showed that clicking an image moves focus to the window, so the find bar cannot be closed by Esc afterwards. That is filed as obelus-acno.
