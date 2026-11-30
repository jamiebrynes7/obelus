---
# obelus-7hbz
title: Assert that a notifier panic is logged
status: todo
type: task
priority: low
created_at: 2026-11-30T23:42:19Z
updated_at: 2026-11-30T23:42:19Z
---

Follow-up from obelus-zzk8 review.

`a_panicking_notifier_neither_fails_create_nor_stops_later_notifications` (crates/obelusd/src/notifier.rs) proves create still replies and later notifications are delivered, but nothing asserts the `tracing::error!` for the panic fires. Capture tracing output in that test (e.g. `tracing::subscriber::with_default` with a writer into a buffer) and assert the error is logged with the session id.

- [ ] The panicking-notifier test asserts the panic is logged
