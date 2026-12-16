---
# obelus-7tjm
title: Mark unread sessions in the sidebar
status: draft
type: feature
created_at: 2026-12-16T20:11:57Z
updated_at: 2026-12-16T20:11:57Z
parent: obelus-fww2
---

Daily-driving feedback: there should be some kind of read/unread marker in the sidebar.

Wanted: a glance at the pending list tells the reviewer which sessions they have not opened yet, apart from those they have looked at but not decided.

- [ ] Decide what makes a session read (suggested: opening it in the app) and whether it can be marked unread again
- [ ] Decide whether the read state survives an app restart, and if so where it lives: with the app, or in the daemon's store, which would also touch the protocol
- [ ] Decide how the marker looks, and whether it applies only to pending sessions (suggested: yes)
- [ ] Update the spec's GUI section, plus Store and Protocol if the state lives there
- [ ] Implement the marker with a test, expose it to VoiceOver so it is not conveyed by colour alone, and capture UI evidence

Use a word other than "reviewed": that already names the per-file tickbox in a diff.
