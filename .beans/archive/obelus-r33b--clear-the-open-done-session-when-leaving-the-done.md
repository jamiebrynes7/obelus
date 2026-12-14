---
# obelus-r33b
title: Clear the open done session when leaving the Done view
status: completed
type: bug
priority: normal
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-09T16:24:40Z
parent: obelus-fww2
---

From dogfooding: open the Done section in the sidebar, open a decided doc, then click the Done header's back button (back to pending). The sidebar returns to pending sessions but the decided session stays rendered in the main pane. show_in_sidebar (window.rs) only flips sidebar_view; leaving the Done view should close a decided session that is open (the main pane goes back to its empty / pick-a-session state). Add a test alongside tests/done_view.rs.

## Summary of Changes

QueueWindow::show_in_sidebar now closes the open session when it switches to the Pending view and the queue holds a decision for that session, so the main pane goes back to its no-open-session state. A pending session left open during a visit to Done stays open. Two tests in tests/done_view.rs pin both cases.

Follow-ups: obelus-gzle (a decided session opened by obelus:// URL while Pending is shown), obelus-qyeh (rename decided_ids after its prune-snapshot role).
