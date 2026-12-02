---
# obelus-uj8e
title: Tell an unreachable daemon apart from a rejected fetch in the content pane
status: completed
type: task
priority: normal
created_at: 2026-11-30T19:59:03Z
updated_at: 2026-12-02T20:46:50Z
---

Spawned by obelus-hysz (ontology review finding 4, code review suggestion 2).

`OpenSession::Unavailable` carries a flattened `String` reason. Two consequences:
- `ClientError::Rejected { code }` loses its `ErrorCode`, so a future "this session is gone" state (pruning, obelus-vqx3) cannot branch on `unknown_session`.
- While obelusd is down, the sidebar's disconnected state and the content pane both report it.

Also a narrow race: if a fetch is still `Loading` when the link reports `Connected`, and the fetch then fails, the session stays `Unavailable` until the next reconnect or a click. Only an `Unavailable` state is retried on reconnect.

## Acceptance criteria
- [x] `Unavailable` separates a daemon-unreachable failure (deferring to `Connection` and retried on reconnect) from a rejection that carries its `ErrorCode`
- [x] A fetch that fails after a reconnect it raced with is retried

## Summary of Changes

- `OpenSession::Unavailable` now carries a `LoadFailure`: `DaemonGone { reason }`, `Rejected { code, reason }` (keeps the protocol `ErrorCode`), or `Failed { reason }`.
- `ClientError::means_daemon_gone` (exhaustive; Unreachable, Connection, Disconnected) is the partition, next to `is_not_running`. A rejected handshake is a `Failed`, not a session rejection.
- The content pane defers to the link's `Connection`: for `DaemonGone` it shows "This session loads once obelusd is back" while the link is down, otherwise the reason. Only `DaemonGone` is retried on reconnect.
- `Link::times_connected` is captured when a fetch starts; a fetch for the open session that fails as `DaemonGone` across a reconnect is retried.
- New ui-scenario `session-opened-as-obelusd-stops` (and `Harness::stop_daemon`).
- Follow-up: obelus-g211 (the sidebar flattens `ClientError` the same way).
