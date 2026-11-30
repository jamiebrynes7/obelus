---
# obelus-asbj
title: Split obelusd into connection handling and an async request handler
status: todo
type: task
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-29T18:32:30Z
parent: obelus-255b
---

Make room for `wait`, `decide`, pruning and notifications.

## What to build

- `connection/`: `mod.rs` (hello, request loop), `reader.rs` (was message_reader), `handler.rs` (async Request -> reply; replaces the sync `respond` run under spawn_blocking).
- `queue.rs` returns a typed `QueueError` (unknown session, already decided, storage) instead of `io::Result`.
- `config.rs`: plain-data `Config { home, retention, prune_every }`, built only in main from the environment. Clock and notifier are passed to `Daemon::start` separately as collaborators (`Clock` replaces the direct `Timestamp::now()`; notifier can be a no-op until notifications land).
- `TestDaemon` accepts a controllable clock and a recording notifier.

## Acceptance criteria

- [ ] Library code never reads the environment; only `main.rs` does
- [ ] The handler can await (e.g. a held request) without blocking other connections
- [ ] A test sets the daemon clock and observes it in `created_at`
- [ ] Existing daemon, client, CLI and GUI tests pass
