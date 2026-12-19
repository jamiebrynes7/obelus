---
# obelus-1cme
title: Name one way for tests to settle the UI
status: completed
type: task
priority: low
created_at: 2026-12-19T16:12:46Z
updated_at: 2026-12-19T16:46:08Z
parent: obelus-2au4
---

Spawned by obelus-7a4y (ontological review, pre-existing).

Tests that check nothing changes settle in different ways: decide_session.rs waits a fixed time (SETTLE, 200ms), read_state.rs runs a fixed number of polls (20 x UI_POLL), and image_lightbox.rs counts frames (FRAMES_TO_SETTLE). Decide whether these are one concept, and if so share it next to wait_until in obelus_app::test_support.

## Todo
- [x] Decide whether the three settle loops are one concept
- [x] Share it if they are

## Summary of Changes

The decide_session.rs SETTLE loops and read_state.rs's 20-poll settle were one concept: a fixed hold that pumps and draws the app so an assertion that nothing changed means something. They are now `settle` and `settle_holding` in obelus_app::test_support (ui_waiting.rs), next to `wait_until`. Both are built on a pure `hold_within`, which has unit tests. `settle_holding` mirrors `wait_until`: it takes a description and a bool condition, and fails naming what stopped being true.

image_lightbox.rs's frame loop is a different concept, a cap on the frames the window may ask for, so it is renamed MOST_FRAMES_THE_WINDOW_MAY_ASK_FOR, and its `settled` local is now `drawn_unprompted`. queue_window.rs's RECONNECT_INTERVAL * 5 sleep stays as is on purpose, since its length depends on the reconnect interval.
