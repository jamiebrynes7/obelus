---
# obelus-m4nw
title: Withdraw a session's notification once it is decided or pruned
status: todo
type: task
created_at: 2026-12-09T16:24:10Z
updated_at: 2026-12-09T16:24:10Z
parent: obelus-fww2
---

From dogfooding: a session's banner stays in Notification Center after the user has already decided it in Obelus.app, so the tray fills with requests that need nothing.

obelusd can withdraw them itself. Each banner is posted with the session id as its request identifier (`Banner::identifier`), and the notifier already subscribes to the queue's events but ignores `Event::Decided` and `Event::Pruned` (`crates/obelusd/src/notifier.rs`). `UNUserNotificationCenter::removeDeliveredNotificationsWithIdentifiers` removes delivered banners by identifier.

Todo:
- [ ] `Notifier` gains a hook for a session leaving the pending queue (decided by any client, or pruned); `NotificationCenter` removes the delivered notification with that session's id
- [ ] The subscriber loop calls it on `Decided` and `Pruned`, off the async runtime like `session_created`, with the same panic isolation
- [ ] Tests: deciding and pruning a session each reach the notifier with its id; a test that the banner's request identifier is the id the removal uses
- [ ] Spec (Notifications): a session's banner is withdrawn once it is decided or pruned
- [ ] Manual check on defiant: decide a session in the app and its banner leaves Notification Center
