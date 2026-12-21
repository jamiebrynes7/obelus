---
# obelus-160k
title: Move window.rs unit tests onto the shared UI waiting helpers
status: completed
type: task
priority: low
created_at: 2026-12-19T16:12:46Z
updated_at: 2026-12-19T18:57:20Z
parent: obelus-2au4
---

Spawned by obelus-7a4y (ontological review, pre-existing).

The in-crate unit tests in crates/obelus-app/src/ui/window.rs keep their own RECONNECT_INTERVAL and DEADLINE and about eight hand-written give-up-at loops (e.g. wait_until_listed). They also poll at RECONNECT_INTERVAL, so one name means both the reconnect interval and the poll interval. obelus-7a4y shared poll_until / UI_DEADLINE / UI_POLL in obelus_app::test_support, but that module is behind #[cfg(feature = "test-support")], so the unit tests cannot reach it.

## Todo
- [x] Gate the waiting module on any(test, feature = "test-support") (or otherwise make it reachable from unit tests)
- [x] Replace window.rs's own deadline/poll loops with poll_until and the shared constants

## Summary of Changes

- Widened the gates on `crate::test_support` and `crate::ui::test_support` to `any(test, feature = "test-support")`, so in-crate unit tests can reach the shared waiting helpers.
- Removed window.rs's own `RECONNECT_INTERVAL`/`DEADLINE` constants from its tests. The link now follows at the shared `RECONNECT_INTERVAL`, and every wait goes through `poll_until` (deadline `UI_DEADLINE`, poll `UI_POLL`), so the reconnect interval and the poll interval are no longer one name.
- The three copied wait-for-decision loops became `wait_until_decided`, and the image wait uses the shared `wait_until`. The helpers are `#[track_caller]` and panic with the full error chain.
- The marked-read wait no longer indexes an empty list.

Follow-up: obelus-fbeo (pre-existing naming and settle findings).
