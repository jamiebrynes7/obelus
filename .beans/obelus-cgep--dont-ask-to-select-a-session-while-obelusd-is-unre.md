---
# obelus-cgep
title: Don't ask to select a session while obelusd is unreachable
status: todo
type: bug
priority: low
created_at: 2026-12-09T16:59:13Z
updated_at: 2026-12-09T16:59:13Z
parent: obelus-fww2
---

Spawned by obelus-e9bd's ontological review. With no session open while obelusd is Connecting or Disconnected, the main pane says "Select a session to read it" (content.rs, the `OpenSession::Nothing` fallthrough), but the sidebar lists no sessions to select (sidebar.rs shows its connecting or disconnected state). Show something true for those states instead, e.g. a quiet notice or nothing at all.

- [ ] Pick the main pane's content while obelusd is Connecting or Disconnected and nothing is open
- [ ] Cover both states in tests/queue_window.rs
