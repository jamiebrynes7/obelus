---
# obelus-7mzt
title: Pin that the queue fills before the link reports Connected
status: todo
type: task
priority: low
created_at: 2026-12-09T16:59:13Z
updated_at: 2026-12-09T16:59:13Z
parent: obelus-fww2
---

Spawned by obelus-e9bd's code review. The sidebar's "No sessions waiting" and the main pane's "Nothing to review" both trust that `Connection::Connected` means the queue holds the subscription snapshot. daemon/link.rs ensures this by replacing the queue on `LinkUpdate::Subscribed` before `show(Connection::Connected)`. Swapping those two calls would make an empty-queue state flash on every connect, and no test would fail.

- [ ] Add a link.rs test asserting that the queue already holds the snapshot by the time Connected is observed
