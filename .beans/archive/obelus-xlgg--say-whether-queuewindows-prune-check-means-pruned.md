---
# obelus-xlgg
title: Say whether QueueWindow's prune check means pruned or gone from decided
status: completed
type: task
priority: low
created_at: 2026-12-19T15:44:19Z
updated_at: 2026-12-19T15:50:51Z
parent: obelus-fww2
---

Spotted by the ontological review of obelus-qyeh. SessionQueue::record receives an explicit Event::Pruned (crates/obelus-app/src/queue/mod.rs), but QueueWindow::close_open_session_once_pruned (crates/obelus-app/src/ui/window.rs) infers pruning as 'in the last-seen decided ids, now absent', which also fires when a resubscribe replaces the queue without that session (spec: 'found ... absent when the app subscribes again'). Decide whether the method should be named for what it detects (gone from the decided set for any reason) or driven by the Pruned event, and make name and behaviour agree.

## Summary of Changes

Done on the obelus-qyeh branch at the user's request. Resolution: the name and the behaviour already agree. A decision is final (a second decide is refused with already_decided), so a decided session leaves the decided set only by being deleted, and the app learns of a deletion one of two ways: a pruned event, or the session's absence when it subscribes again (a prune it missed while disconnected). The last-seen diff in close_open_session_once_pruned covers both; driving it from Event::Pruned alone would miss the second. Pinned both routes with window tests (nothing_is_open_once_the_open_decided_session_is_announced_pruned and ..._is_absent_on_subscribing_again, sharing an open_a_decided_session setup); before, only the resubscribe route was tested, under a name that did not say so.
