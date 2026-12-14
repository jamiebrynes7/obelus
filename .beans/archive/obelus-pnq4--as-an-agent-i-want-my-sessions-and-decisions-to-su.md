---
# obelus-pnq4
title: As an agent, I want my sessions and decisions to survive a daemon restart
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-12-01T12:18:41Z
parent: obelus-255b
blocked_by:
    - obelus-p62k
    - obelus-xn4i
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Store, Error handling

## What to build

Restarting `obelusd` rebuilds its index from the store, so nothing filed or decided is lost.

## Acceptance criteria

- [x] After a restart, a pending session is still pending and `wait` on a decided session returns its decision
- [x] A `wait` open while the daemon dies exits 2
- [x] Verified by committed tests that `nix flake check` runs: an integration test that kills and restarts the daemon mid-scenario

## Summary of Changes

`Store::open` now rebuilds the in-memory index by scanning `sessions/`: each session directory is loaded from `session.json` and an optional `decision.json` through a new `store/loading.rs`, which also backs the test-support readers. Staging leftovers are passed over (`staging::is_staging_entry`); entries that are not session ids, and corrupt sessions (`CorruptSession`, including a record whose id disagrees with its directory), are logged and skipped, left on disk. Store tests cover reopen and skipping; CLI tests stop and restart the daemon mid-scenario: pending and decided sessions survive, and a `wait` open when the daemon dies exits 2 and a rerun after restart collects the decision.

Follow-up: obelus-7wp4 (missing snapshot file at startup).
