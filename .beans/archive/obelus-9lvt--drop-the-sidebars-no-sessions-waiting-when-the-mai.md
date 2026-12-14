---
# obelus-9lvt
title: Drop the sidebar's "No sessions waiting" when the main pane says so
status: completed
type: task
priority: normal
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-09T18:06:20Z
parent: obelus-fww2
blocked_by:
    - obelus-e9bd
---

From dogfooding: with an empty queue the sidebar shows "No sessions waiting" (sidebar.rs empty-queue notice) while the main pane also tells the reviewer there is nothing to do, so it is said twice. Leave the empty sidebar quiet (keeping the Done entry) and let the main pane carry the message. Pairs with the empty-queue illustration bean.

## Summary of Changes

The sidebar's pending view no longer shows the "No sessions waiting" notice when nothing is pending; it stays empty, with the Done entry still at its foot when there are decided sessions, and the main pane's "Nothing to review" carries the message alone. Tests now assert the sidebar shows no status in that state (with and without Done), plus that returning from an opened decided session to an empty Pending view shows "Nothing to review". A new done-offered-with-nothing-pending UI scenario renders the state. obelus-7mzt and obelus-tdvq no longer cite the removed notice.
