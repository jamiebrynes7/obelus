---
# obelus-xo5g
title: Fix flaky pending_and_decided_sessions_survive_a_daemon_restart
status: completed
type: bug
priority: normal
created_at: 2026-12-03T10:04:37Z
updated_at: 2026-12-03T11:01:56Z
---

Spawned while working obelus-k60a. In one full `cargo test --workspace` run, crates/obelus/tests/cli/wait.rs `pending_and_decided_sessions_survive_a_daemon_restart` panicked at crates/obelusd/src/test_support/daemon.rs:111 (`expect("start obelusd")` inside `TestDaemon::restart`). Five reruns of the cli suite passed. Likely the restarted Daemon::start racing the stopped instance's teardown (instance lock or socket) — TestDaemon::stop drops the runtime but may not wait for the old instance to release what the new one claims.

- [x] Reproduce under load (loop the test, or nextest with many threads)
- [x] Make the stopped instance release its lock before the next one starts (explicit unlock in InstanceLock's Drop, not a wait in TestDaemon::restart)

## Summary of Changes

Reproduced with `cargo test --test cli -- --test-threads=64` in crates/obelus: 10 of 40 runs failed with `start obelusd: AlreadyRunning`. The cause was not TestDaemon teardown. The instance lock is a flock, and a flock belongs to the open file description, not to the fd. When another test thread spawns a process (`obelus`, `git`), the child briefly holds a duplicate of every fd until exec closes the CLOEXEC ones. A drop of the lock File during that window leaves the lock held, so the restarted daemon saw it taken.

InstanceLock now unlocks explicitly in Drop, so the lock goes away with the InstanceLock value whatever duplicates of its descriptor exist. A failed unlock is logged. The field `_held` is now `locked_file`. A regression test keeps a `try_clone` duplicate alive across the drop and checks that the lock can be re-acquired. It fails without the Drop impl. After the change: 0 of 40 runs failed.

Follow-up: obelus-xp20 (the store borrows the lock instead of owning it).
