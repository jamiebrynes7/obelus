---
# obelus-r33b
title: Clear the open done session when leaving the Done view
status: todo
type: bug
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-09T16:01:54Z
parent: obelus-fww2
---

From dogfooding: open the Done section in the sidebar, open a decided doc, then click the Done header's back button (back to pending). The sidebar returns to pending sessions but the decided session stays rendered in the main pane. show_in_sidebar (window.rs) only flips sidebar_view; leaving the Done view should close a decided session that is open (the main pane goes back to its empty / pick-a-session state). Add a test alongside tests/done_view.rs.
