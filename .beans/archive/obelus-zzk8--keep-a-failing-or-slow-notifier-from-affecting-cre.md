---
# obelus-zzk8
title: Keep a failing or slow notifier from affecting create
status: completed
type: task
priority: normal
created_at: 2026-11-30T09:13:04Z
updated_at: 2026-11-30T23:42:27Z
---

Follow-up from obelus-asbj review.

`Queue::create` calls `Notifier::session_created` after the store lock drops, inside the handler's `spawn_blocking` closure. A real (macOS) notifier that panics would turn into a `JoinError`, closing the connection without a reply even though the session was stored and `created` was broadcast; a slow one delays the create reply.

## Acceptance criteria

- [x] A notifier failure is logged, never fails or drops the `create` reply
- [x] A test pins that the notifier is never called while the store lock is held (e.g. a notifier that calls back into the queue)

## Summary of Changes

- `Queue` no longer holds or calls a notifier. `Daemon::start` subscribes to the queue's existing bounded `created` broadcast and passes the receiver to `<dyn Notifier>::subscribe_to`. That spawns a tokio task which runs each `session_created` call through `spawn_blocking`, one call at a time and in store order. The `create` reply never waits for it.
- A panic comes back as a `JoinError`. It is logged with the session id and the task keeps going. A notifier that lags past the event backlog logs and skips notifications, the same way a lagging subscriber is handled. When the queue drops or the runtime shuts down, the task ends.
- Tests in `notifier.rs` cover three cases: a notifier that calls back into the queue, which would deadlock `create` if it were ever called under the store lock; a slow (gated) notifier; and a notifier that panics on its first call.
- `RecordingNotifier::wait_for_created` replaces `created()`, because delivery is now asynchronous.
- Spec: the `create` data-flow step and the error-handling table now describe the notifier as a subscriber.

Follow-ups: obelus-7hbz (assert the panic is logged), obelus-uah3 (decide the macOS notifier's posting thread).
