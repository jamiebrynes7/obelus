---
# obelus-asbj
title: Split obelusd into connection handling and an async request handler
status: completed
type: task
priority: normal
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-30T09:13:26Z
parent: obelus-255b
---

Make room for `wait`, `decide`, pruning and notifications.

## What to build

- `connection/`: `mod.rs` (hello, request loop), `reader.rs` (was message_reader), `handler.rs` (async Request -> reply; replaces the sync `respond` run under spawn_blocking).
- `queue.rs` returns a typed `QueueError` (unknown session, storage; "already decided" arrives with `decide`) instead of `io::Result`.
- `config.rs`: plain-data `Config { home, retention, prune_every }`, built only in main from the environment. Clock and notifier are passed to `Daemon::start` separately as collaborators (`Clock` replaces the direct `Timestamp::now()`; notifier can be a no-op until notifications land).
- `TestDaemon` accepts a controllable clock and a recording notifier.

## Acceptance criteria

- [x] Library code never reads the environment; only `main.rs` does
- [x] The handler can await (e.g. a held request) without blocking other connections
- [x] A test sets the daemon clock and observes it in `created_at`
- [x] Existing daemon, client, CLI and GUI tests pass

## Summary of Changes

- obelusd's connection handling moved to `connection/`: `mod.rs` (hello and request loop), `reader.rs` (was `message_reader`), `handler.rs` (an async `handle(Request) -> Reply` that offloads lock-holding queue calls to `spawn_blocking`).
- `Queue` returns `QueueError` (`UnknownSession`, `Storage`); `get` no longer returns an `Option`. "Already decided" is left for the `decide` work.
- `Config { home, retention, prune_every }` is plain data with the spec defaults (30 days, daily). Only `main.rs` builds it from the environment.
- `Clock` (`SystemClock`) and `Notifier` (`SilentNotifier`) are passed into `Daemon::start`. The notifier runs after the store lock drops.
- `TestDaemon` has a `TestClock` (settable, 1 ms tick per reading) and a `RecordingNotifier`. New tests cover the clock in `created_at`, notification on create, and the clock tick.
- Follow-up: obelus-zzk8 (stop a failing or slow notifier from affecting create).
