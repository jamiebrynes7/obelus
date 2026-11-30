---
# obelus-uj8e
title: Tell an unreachable daemon apart from a rejected fetch in the content pane
status: todo
type: task
created_at: 2026-11-30T19:59:03Z
updated_at: 2026-11-30T19:59:03Z
---

Spawned by obelus-hysz (ontology review finding 4, code review suggestion 2).

`OpenSession::Unavailable` carries a flattened `String` reason. Two consequences:
- `ClientError::Rejected { code }` loses its `ErrorCode`, so a future "this session is gone" state (pruning, obelus-vqx3) cannot branch on `unknown_session`.
- While obelusd is down, the sidebar's disconnected state and the content pane both report it.

Also a narrow race: if a fetch is still `Loading` when the link reports `Connected`, and the fetch then fails, the session stays `Unavailable` until the next reconnect or a click. Only an `Unavailable` state is retried on reconnect.

## Acceptance criteria
- [ ] `Unavailable` separates a daemon-unreachable failure (deferring to `Connection` and retried on reconnect) from a rejection that carries its `ErrorCode`
- [ ] A fetch that fails after a reconnect it raced with is retried
