---
# obelus-9lvt
title: Drop the sidebar's "No sessions waiting" when the main pane says so
status: todo
type: task
priority: normal
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-09T16:02:01Z
parent: obelus-fww2
blocked_by:
    - obelus-e9bd
---

From dogfooding: with an empty queue the sidebar shows "No sessions waiting" (sidebar.rs empty-queue notice) while the main pane also tells the reviewer there is nothing to do, so it is said twice. Leave the empty sidebar quiet (keeping the Done entry) and let the main pane carry the message. Pairs with the empty-queue illustration bean.
