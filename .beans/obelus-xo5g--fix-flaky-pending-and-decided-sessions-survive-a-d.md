---
# obelus-xo5g
title: Fix flaky pending_and_decided_sessions_survive_a_daemon_restart
status: todo
type: bug
created_at: 2026-12-03T10:04:37Z
updated_at: 2026-12-03T10:04:37Z
---

Spawned while working obelus-k60a. In one full `cargo test --workspace` run, crates/obelus/tests/cli/wait.rs `pending_and_decided_sessions_survive_a_daemon_restart` panicked at crates/obelusd/src/test_support/daemon.rs:111 (`expect("start obelusd")` inside `TestDaemon::restart`). Five reruns of the cli suite passed. Likely the restarted Daemon::start racing the stopped instance's teardown (instance lock or socket) — TestDaemon::stop drops the runtime but may not wait for the old instance to release what the new one claims.

- [ ] Reproduce under load (loop the test, or nextest with many threads)
- [ ] Make TestDaemon::restart wait for the stopped instance to release before starting the next
