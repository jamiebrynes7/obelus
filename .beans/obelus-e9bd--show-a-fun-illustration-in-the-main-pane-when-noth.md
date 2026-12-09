---
# obelus-e9bd
title: Show a fun illustration in the main pane when nothing is waiting for review
status: todo
type: feature
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-09T16:01:54Z
parent: obelus-fww2
---

From dogfooding: when the queue is empty the main pane only shows the plain "Select a session to read it" notice (content.rs, OpenSession::Nothing). Give the empty queue its own state with a friendly, on-brand graphic and a line like "Nothing to review", distinct from 'sessions waiting but none selected'. Works in light and dark appearance; render it with producing-ui-evidence.
