---
# obelus-m4nw
title: Withdraw a session's notification once it is decided or pruned
status: completed
type: task
priority: normal
created_at: 2026-12-09T16:24:10Z
updated_at: 2026-12-11T17:28:58Z
parent: obelus-fww2
---

From dogfooding: a session's banner stays in Notification Center after the user has already decided it in Obelus.app, so the tray fills with requests that need nothing.

obelusd can withdraw them itself. Each banner is posted with the session id as its request identifier (`Banner::identifier`), and the notifier already subscribes to the queue's events but ignores `Event::Decided` and `Event::Pruned` (`crates/obelusd/src/notifier.rs`). `UNUserNotificationCenter::removeDeliveredNotificationsWithIdentifiers` removes delivered banners by identifier.

Todo:
- [x] `Notifier` gains a hook for a session leaving the pending queue (decided by any client, or pruned); `NotificationCenter` removes the delivered notification with that session's id
- [x] The subscriber loop calls it on `Decided` and `Pruned`, off the async runtime like `session_created`, with the same panic isolation
- [x] Tests: deciding and pruning a session each reach the notifier with its id; a test that the banner's request identifier is the id the removal uses
- [x] Spec (Notifications): a session's banner is withdrawn once it is decided or pruned
- [x] ~~Manual check on defiant: decide a session in the app and its banner leaves Notification Center~~ moved to obelus-ib8p (needs the deployed build)

## Summary of Changes

- `Notifier` gains `session_decided(&SessionSummary)` and `session_pruned(&SessionId)`, mirroring `session_created`. The subscriber loop dispatches every queue event through one `spawn_blocking` path, so all three hooks share off-runtime execution and panic isolation.
- `NotificationCenter` withdraws the delivered banner whose request identifier is the session id (`banner_identifier_of`, shared with `Banner::for_session`) on decide and on prune. Prune is a catch-up for a `decided` event the notifier skipped by lagging. `remove_delivered` is renamed `withdraw_all_delivered` so one verb names the operation.
- `RecordingNotifier` records decided and pruned sessions. New tests: deciding and pruning each reach the notifier; the withdrawal names the banner's request identifier; a notifier that panics on decided/pruned does not stop later notifications.
- Spec (Notifications, failure table) updated.
- Follow-ups: obelus-llna (one carrier for a banner's session id), obelus-ib8p (manual check on defiant after deploy).
