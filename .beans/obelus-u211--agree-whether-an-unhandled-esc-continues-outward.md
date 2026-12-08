---
# obelus-u211
title: Agree whether an unhandled Esc continues outward
status: todo
type: task
created_at: 2026-12-08T21:55:25Z
updated_at: 2026-12-08T21:55:25Z
---

Spawned by obelus-e3wv's ontology review.

`QueueWindow::close_lightbox` propagates Esc with `cx.propagate()` when no lightbox is open (`crates/obelus-app/src/ui/window.rs`), while `close_find` returns without propagating when the find bar is closed. The two disagree on whether an Esc they do not handle continues outward. Nothing depends on it today.

- [ ] Pick one rule for an Esc handler with nothing to close, and apply it to both
