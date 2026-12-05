---
# obelus-uah3
title: Decide which thread the macOS notifier posts from
status: todo
type: task
priority: normal
created_at: 2026-11-30T23:42:19Z
updated_at: 2026-12-05T13:14:53Z
blocked_by:
    - obelus-0s34
---

Follow-up from obelus-zzk8.

`Notifier::session_created` now runs on tokio's blocking pool. A task subscribed to the queue's `created` events (`<dyn Notifier>::subscribe_to` in crates/obelusd/src/notifier.rs) dispatches each call through `spawn_blocking`. The spec puts notification-centre work on the main dispatch queue (`dispatchMain`, see the Notifications section and obelus-xz6e). When the real `UNUserNotificationCenter` notifier lands (obelus-0s34), decide whether it posts from the blocking pool or hands off to the main queue, and record the decision in the spec.

- [ ] Decide and record the posting thread for the macOS notifier
