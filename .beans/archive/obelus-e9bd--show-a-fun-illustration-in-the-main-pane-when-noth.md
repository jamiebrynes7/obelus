---
# obelus-e9bd
title: Show a fun illustration in the main pane when nothing is waiting for review
status: completed
type: feature
priority: normal
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-09T16:59:24Z
parent: obelus-fww2
---

From dogfooding: when the queue is empty the main pane only shows the plain "Select a session to read it" notice (content.rs, OpenSession::Nothing). Give the empty queue its own state with a friendly, on-brand graphic and a line like "Nothing to review", distinct from 'sessions waiting but none selected'. Works in light and dark appearance; render it with producing-ui-evidence.

## Summary of Changes

The main pane gets its own state for an empty queue: a green check badge, the headline "Nothing to review" and the line "Sessions appear as agents file them" (ui/nothing_to_review.rs). The user picked this over five other illustrations in the acceptance pass. It shows in the Pending view while obelusd is connected and nothing is pending. In the Done view, and whenever sessions are waiting, the pane keeps "Select a session to read it". The badge is drawn from theme colours: the success disc with a tick in the window's background colour, which reads in light and dark. content_pane takes a ContentSessions bundle (open session, queue, listed sidebar view), modelled on SidebarSessions. Covered by tests in queue_window.rs and done_view.rs, plus a `nothing-pending` ui-scenario.

Follow-ups: obelus-obgj, obelus-cgep, obelus-7mzt.
