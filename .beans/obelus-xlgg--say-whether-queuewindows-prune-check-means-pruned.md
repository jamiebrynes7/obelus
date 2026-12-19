---
# obelus-xlgg
title: Say whether QueueWindow's prune check means pruned or gone from decided
status: todo
type: task
priority: low
created_at: 2026-12-19T15:44:19Z
updated_at: 2026-12-19T15:44:19Z
parent: obelus-fww2
---

Spotted by the ontological review of obelus-qyeh. SessionQueue::record receives an explicit Event::Pruned (crates/obelus-app/src/queue/mod.rs), but QueueWindow::close_open_session_once_pruned (crates/obelus-app/src/ui/window.rs) infers pruning as 'in the last-seen decided ids, now absent', which also fires when a resubscribe replaces the queue without that session (spec: 'found ... absent when the app subscribes again'). Decide whether the method should be named for what it detects (gone from the decided set for any reason) or driven by the Pruned event, and make name and behaviour agree.
