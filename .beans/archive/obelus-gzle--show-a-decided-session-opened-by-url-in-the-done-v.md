---
# obelus-gzle
title: Show a decided session opened by URL in the Done view
status: completed
type: bug
priority: normal
created_at: 2026-12-09T16:24:35Z
updated_at: 2026-12-11T17:42:09Z
parent: obelus-fww2
---

Spotted while reviewing obelus-r33b. open_session_url (crates/obelus-app/src/app.rs) calls QueueWindow::open without looking at sidebar_view, so following an obelus:// link to a decided session while the sidebar shows Pending leaves it open next to the pending list. That is the same state obelus-r33b fixes for the Done back button, reached another way. A likely fix: opening a decided session switches the sidebar to SidebarView::Done, so the open session's decided status decides the view. Add a test.

## Summary of Changes

An open decided session now lists the sidebar under Done. QueueWindow::open and the queue observer both call list_an_open_decided_session_under_done, which switches a Pending sidebar to Done through show_in_sidebar when the queue holds a decision for the open session. The observer call covers a URL opened before the queue snapshot arrives. show_in_sidebar's Pending branch and the new helper share open_session_is_decided. Tests in done_view.rs cover a URL opened after the queue has loaded and one opened before it arrives. open_url_of and open_session_title moved to obelus_app::test_support, and done_view.rs builds approvals with an approve helper.
