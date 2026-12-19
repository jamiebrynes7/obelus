---
# obelus-1cme
title: Name one way for tests to settle the UI
status: todo
type: task
priority: low
created_at: 2026-12-19T16:12:46Z
updated_at: 2026-12-19T16:12:46Z
parent: obelus-2au4
---

Spawned by obelus-7a4y (ontological review, pre-existing).

Tests that check nothing changes settle in different ways: decide_session.rs waits a fixed time (SETTLE, 200ms), read_state.rs runs a fixed number of polls (20 x UI_POLL), and image_lightbox.rs counts frames (FRAMES_TO_SETTLE). Decide whether these are one concept, and if so share it next to wait_until in obelus_app::test_support.

## Todo
- [ ] Decide whether the three settle loops are one concept
- [ ] Share it if they are
