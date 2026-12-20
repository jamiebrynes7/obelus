---
# obelus-fbeo
title: Finish the obelus-app test wait-helper family
status: todo
type: task
priority: low
created_at: 2026-12-19T18:57:10Z
updated_at: 2026-12-20T10:20:32Z
parent: obelus-2au4
---

Spawned by obelus-160k (ontological review, pre-existing).

- crates/obelus-app/src/ui/window.rs's test helper `wait_for` is the only wait helper not named `wait_until_*` (its siblings `wait_until_listed`, `wait_until_decided` and the shared `wait_until` all are). Rename it, e.g. `wait_until_open_session`.
- crates/obelus-app/tests/queue_window.rs sleeps for `RECONNECT_INTERVAL * 5` and then checks that a state still holds. The shared `settle_holding` expresses "stays true for a while". Decide whether to move it there with an explicit duration. It may be right as written, because the reconnect interval is the meaningful duration in that test.

## Todo
- [ ] Rename window.rs's `wait_for` into the `wait_until_*` family
- [ ] Decide whether queue_window.rs's reconnect-interval sleep should use `settle_holding`


## Update (2026-12-20)

This is related to obelus-ai8q (shared obelus-app test support, epic obelus-04d3), which may complete the rename.
