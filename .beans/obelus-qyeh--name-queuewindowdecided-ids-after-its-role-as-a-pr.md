---
# obelus-qyeh
title: Name QueueWindow::decided_ids after its role as a prune snapshot
status: todo
type: task
priority: low
created_at: 2026-12-09T16:24:35Z
updated_at: 2026-12-09T16:24:35Z
parent: obelus-fww2
---

Spotted while reviewing obelus-r33b. QueueWindow::decided_ids (crates/obelus-app/src/ui/window.rs) is named like the window's record of which sessions are decided, but its only use is the previous-snapshot comparison in close_open_session_once_pruned. Whether a session is decided comes from the queue (SessionQueue::decision / is_pending). Rename it after its role (for example previously_decided) so nobody reads it as a second source of truth.
