---
# obelus-cgep
title: Don't ask to select a session while obelusd is unreachable
status: completed
type: bug
priority: low
created_at: 2026-12-09T16:59:13Z
updated_at: 2026-12-19T18:27:57Z
parent: obelus-fww2
---

Spawned by obelus-e9bd's ontological review. With no session open while obelusd is Connecting or Disconnected, the main pane says "Select a session to read it" (content.rs, the `OpenSession::Nothing` fallthrough), but the sidebar lists no sessions to select (sidebar.rs shows its connecting or disconnected state). Show something true for those states instead, e.g. a quiet notice or nothing at all.

- [x] Pick the main pane's content while obelusd is Connecting or Disconnected and nothing is open
- [x] Cover both states in tests/queue_window.rs

## Decision

At user acceptance the user asked for the status in the main pane rather than an empty pane, and chose to move it there: with no session open while obelusd is Connecting or Disconnected, the main pane shows the connection status centred, like "Nothing to review", and the sidebar is blank. With a session open, the sidebar keeps the status.

## Summary of Changes

With no session open while obelusd is Connecting or Disconnected, the main pane now shows the connection status centred ("Connecting to obelusd…", or "obelusd is not reachable. Retrying…" with the reason) instead of "Select a session to read it", and the sidebar is blank. With a session open the sidebar keeps the status. The main pane's nothing-open case is an exhaustive match on Connection, so a new connection state cannot fall back to asking for a selection. The centred frame shared by main-pane notices is now notice::centred. The disconnected alerts announce the headline as well as the reason. Covered by three tests in tests/queue_window.rs and the nothing-open-as-obelusd-stops UI scenario.
