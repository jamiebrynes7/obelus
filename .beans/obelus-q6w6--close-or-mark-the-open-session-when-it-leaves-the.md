---
# obelus-q6w6
title: Close or mark the open session when it leaves the queue
status: todo
type: task
created_at: 2026-11-30T19:59:03Z
updated_at: 2026-11-30T19:59:03Z
---

Spawned by obelus-hysz (code review suggestion 3).

`QueueWindow` keeps showing the open session after its sidebar row disappears, whether the session was decided, pruned or dropped by a resubscribe snapshot. obelus-k8lt (decide) and obelus-4jez (history) inherit this. The spec says that after submitting, the next pending session is selected.

## Acceptance criteria
- [ ] When the open session leaves the pending list, the content pane follows the spec's rule (select the next pending session, or show it read-only as Done)
