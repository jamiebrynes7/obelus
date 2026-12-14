---
# obelus-uah3
title: Decide which thread the macOS notifier posts from
status: completed
type: task
priority: normal
created_at: 2026-11-30T23:42:19Z
updated_at: 2026-12-06T18:08:38Z
blocked_by:
    - obelus-0s34
---

Follow-up from obelus-zzk8.

`Notifier::session_created` now runs on tokio's blocking pool. A task subscribed to the queue's `created` events (`<dyn Notifier>::subscribe_to` in crates/obelusd/src/notifier.rs) dispatches each call through `spawn_blocking`. The spec puts notification-centre work on the main dispatch queue (`dispatchMain`, see the Notifications section and obelus-xz6e). When the real `UNUserNotificationCenter` notifier lands (obelus-0s34), decide whether it posts from the blocking pool or hands off to the main queue, and record the decision in the spec.

- [x] Decide and record the posting thread for the macOS notifier

## Summary of Changes

Settled in obelus-0s34. The macOS notifier posts from tokio's blocking pool, where the notifier subscriber already runs it. `UNUserNotificationCenter` is thread-safe and calls its completion handlers on its own queue, and the blocking-pool thread waits for them through a channel with bounded waits: 10 minutes for the authorisation prompt, 10 seconds for anything else. The main dispatch queue is left to the click delegate (obelus-xz6e). This is recorded in the spec's Notifications section, together with the lag that can happen while the first prompt is open.
