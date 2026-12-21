---
# obelus-7tjm
title: Mark unread sessions in the sidebar
status: completed
type: feature
priority: normal
created_at: 2026-12-16T20:11:57Z
updated_at: 2026-12-19T15:10:43Z
parent: obelus-fww2
---

Daily-driving feedback: there should be some kind of read/unread marker in the sidebar.

Wanted: a glance at the pending list tells the reviewer which sessions they have not opened yet, apart from those they have looked at but not decided.

- [x] Decide what makes a session read (suggested: opening it in the app) and whether it can be marked unread again
- [x] Decide whether the read state survives an app restart, and if so where it lives: with the app, or in the daemon's store, which would also touch the protocol
- [x] Decide how the marker looks, and whether it applies only to pending sessions (suggested: yes)
- [x] Write the design down: docs/specs/2026-12-18-unread-sessions.md (supersedes the relevant parts of the main spec's Store, Protocol and GUI)
- [ ] Implement the child tasks (each carries its tests and evidence)

Use a word other than "reviewed": that already names the per-file tickbox in a diff.

**Spec:** docs/specs/2026-12-18-unread-sessions.md

**Testing seam:** obelusd store/protocol tests and the protocol crate's wire-shape tests; obelus-app tests for the sidebar and the read timer; a UI evidence scenario with read and unread rows.

## Summary of Changes

Both children landed: pending sessions show a read/unread dot, the row menu toggles read state through the daemon (j6rw), and a session open for 2 seconds in the key window becomes read (nfk4).
