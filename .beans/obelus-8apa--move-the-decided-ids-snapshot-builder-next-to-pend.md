---
# obelus-8apa
title: Move the decided-ids snapshot builder next to PendingOrder in queue/
status: todo
type: task
priority: low
created_at: 2026-12-19T15:44:19Z
updated_at: 2026-12-19T15:44:19Z
parent: obelus-fww2
---

Spotted by the ontological review of obelus-qyeh. The pending snapshot is a queue-module type (PendingOrder::of, crates/obelus-app/src/queue/pending_order.rs), but the decided snapshot is a free fn decided_ids in crates/obelus-app/src/ui/window.rs, and a near-duplicate test helper with the same name sits in crates/obelus-app/src/queue/mod.rs tests. Give the decided snapshot a home in queue/ beside PendingOrder so both snapshots QueueWindow diffs come from the same place.
