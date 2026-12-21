---
# obelus-qyeh
title: Name QueueWindow::decided_ids after its role as a prune snapshot
status: completed
type: task
priority: low
created_at: 2026-12-09T16:24:35Z
updated_at: 2026-12-19T15:44:25Z
parent: obelus-fww2
---

Spotted while reviewing obelus-r33b. QueueWindow::decided_ids (crates/obelus-app/src/ui/window.rs) is named like the window's record of which sessions are decided, but its only use is the previous-snapshot comparison in close_open_session_once_pruned. Whether a session is decided comes from the queue (SessionQueue::decision / is_pending). Rename it after its role (for example previously_decided) so nobody reads it as a second source of truth.

## Summary of Changes

Renamed QueueWindow's two queue snapshots after their role: decided_ids became last_seen_decided_ids and, for the same reason (ontological review), pending_order became last_seen_pending_order. Both observer handlers (follow_open_session_out_of_pending, close_open_session_once_pruned) now compute the current state into a local, compare it to the last-seen snapshot, then store it, so neither field is ever read as the current state. Added a test that a session filed while nothing is open is still followed once it stops pending, pinning that the snapshot updates with no session open. Follow-ups: obelus-xlgg, obelus-8apa.
