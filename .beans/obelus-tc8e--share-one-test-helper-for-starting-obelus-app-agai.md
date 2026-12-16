---
# obelus-tc8e
title: Share one test helper for starting obelus-app against a TestDaemon
status: todo
type: task
priority: low
created_at: 2026-12-16T14:19:47Z
updated_at: 2026-12-16T14:19:47Z
---

Found by the ontological review of obelus-eiq8 (pre-existing, not caused by it).

About 14 integration test files each define their own `start_app` that builds a `Config` from a `TestDaemon` home and starts the app (e.g. `crates/obelus-app/tests/find.rs`, `crates/obelus-app/tests/queue_window.rs`, `crates/obelus/tests/cli/decide_in_app.rs`). obelus-eiq8 routed each through `obelus_app::test_support::start_and_wait_for_window`, but the per-file Config construction is still repeated.

## Todo
- [ ] One test_support helper starts the app against a TestDaemon home (with optional user_home / reconnect interval)
- [ ] The integration tests use it instead of their own start_app copies
