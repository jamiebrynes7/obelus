---
# obelus-8apa
title: Move the decided-ids snapshot builder next to PendingOrder in queue/
status: completed
type: task
priority: low
created_at: 2026-12-19T15:44:19Z
updated_at: 2026-12-19T15:50:00Z
parent: obelus-fww2
---

Spotted by the ontological review of obelus-qyeh. The pending snapshot is a queue-module type (PendingOrder::of, crates/obelus-app/src/queue/pending_order.rs), but the decided snapshot is a free fn decided_ids in crates/obelus-app/src/ui/window.rs, and a near-duplicate test helper with the same name sits in crates/obelus-app/src/queue/mod.rs tests. Give the decided snapshot a home in queue/ beside PendingOrder so both snapshots QueueWindow diffs come from the same place.

## Summary of Changes

Done on the obelus-qyeh branch at the user's request. Added queue::DecidedIds (crates/obelus-app/src/queue/decided_ids.rs) beside PendingOrder, with DecidedIds::of(queue) and contains, and made QueueWindow's last_seen_decided_ids a DecidedIds, removing the free fn decided_ids from window.rs. Renamed the queue tests' same-named helper to decided_newest_first_ids, since it checks the decided list's order rather than building the snapshot.
