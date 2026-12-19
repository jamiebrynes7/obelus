---
# obelus-160k
title: Move window.rs unit tests onto the shared UI waiting helpers
status: todo
type: task
priority: low
created_at: 2026-12-19T16:12:46Z
updated_at: 2026-12-19T16:12:46Z
parent: obelus-2au4
---

Spawned by obelus-7a4y (ontological review, pre-existing).

The in-crate unit tests in crates/obelus-app/src/ui/window.rs keep their own RECONNECT_INTERVAL and DEADLINE and about eight hand-written give-up-at loops (e.g. wait_until_listed). They also poll at RECONNECT_INTERVAL, so one name means both the reconnect interval and the poll interval. obelus-7a4y shared poll_until / UI_DEADLINE / UI_POLL in obelus_app::test_support, but that module is behind #[cfg(feature = "test-support")], so the unit tests cannot reach it.

## Todo
- [ ] Gate the waiting module on any(test, feature = "test-support") (or otherwise make it reachable from unit tests)
- [ ] Replace window.rs's own deadline/poll loops with poll_until and the shared constants
