---
# obelus-vqx3
title: As a user, I want old decided sessions cleared out automatically
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-12-02T10:40:24Z
parent: obelus-255b
blocked_by:
    - obelus-p62k
    - obelus-asbj
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Store (retention)

## What to build

`obelusd` deletes decided sessions older than 30 days, at startup and once a day.

## Acceptance criteria

- [x] A decided session older than 30 days is deleted; a pending session of any age is kept
- [x] Subscribers receive a `pruned` event
- [x] Verified by committed tests that `nix flake check` runs: daemon tests with an injected clock

## Summary of Changes

- protocol: new `Event::Pruned { id }` (`{"type":"pruned","id":...}`).
- store: `Store::prune_decided_before(cutoff)` removes each expired decided session by renaming its directory to its staging name and deleting it (`remove_directory_atomically`), so an interrupted removal is swept at the next startup. A directory already gone counts as pruned; any other failure is logged and retried at the next prune.
- queue: `Queue::prune_decided_longer_ago_than(retention)` computes the cutoff from the injected clock and broadcasts one `pruned` event per session under the store lock.
- daemon: prunes synchronously in `Daemon::start` and every `Config::prune_every` (daily) from a task spawned in `serve`, off the runtime via `spawn_blocking`.
- app: `SessionQueue` forgets a pruned session; the notifier ignores the event.
- spec: Store section states the pruning lag, failure handling and that staging entries cover removals too; `list` is "pending, plus decided not yet pruned".
- Tests: store, staging, queue and config unit tests; daemon tests with the injected `TestClock` for startup pruning, retention boundary, and the `pruned` event streaming to a subscriber (`TestDaemon::start_pruning_every`).

Follow-up: obelus-hcp3 (version or tolerate new event types on the wire).
