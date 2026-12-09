---
# obelus-gzle
title: Show a decided session opened by URL in the Done view
status: todo
type: bug
created_at: 2026-12-09T16:24:35Z
updated_at: 2026-12-09T16:24:35Z
parent: obelus-fww2
---

Spotted while reviewing obelus-r33b. open_session_url (crates/obelus-app/src/app.rs) calls QueueWindow::open without looking at sidebar_view, so following an obelus:// link to a decided session while the sidebar shows Pending leaves it open next to the pending list. That is the same state obelus-r33b fixes for the Done back button, reached another way. A likely fix: opening a decided session switches the sidebar to SidebarView::Done, so the open session's decided status decides the view. Add a test.
