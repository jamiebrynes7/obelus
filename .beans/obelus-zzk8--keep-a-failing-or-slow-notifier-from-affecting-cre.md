---
# obelus-zzk8
title: Keep a failing or slow notifier from affecting create
status: todo
type: task
created_at: 2026-11-30T09:13:04Z
updated_at: 2026-11-30T09:13:04Z
---

Follow-up from obelus-asbj review.

`Queue::create` calls `Notifier::session_created` after the store lock drops, inside the handler's `spawn_blocking` closure. A real (macOS) notifier that panics would turn into a `JoinError`, closing the connection without a reply even though the session was stored and `created` was broadcast; a slow one delays the create reply.

## Acceptance criteria

- [ ] A notifier failure is logged, never fails or drops the `create` reply
- [ ] A test pins that the notifier is never called while the store lock is held (e.g. a notifier that calls back into the queue)
