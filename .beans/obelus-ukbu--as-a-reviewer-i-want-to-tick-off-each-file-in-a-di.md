---
# obelus-ukbu
title: As a reviewer, I want to tick off each file in a diff as reviewed
status: todo
type: feature
priority: normal
created_at: 2026-12-03T21:00:09Z
updated_at: 2026-12-03T21:00:14Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

Each file's header in a review diff gets a "Reviewed" tickbox, so a reviewer can track progress through a large diff. Ticking a file collapses it (obelus-r8yr), and the diff's file tree (crates/obelus-app/src/ui/file_tree.rs) marks reviewed files. The header or file tree shows progress, e.g. "3 / 12 reviewed".

This has data-model consequences. Settle them with the user before building:
- where the state lives: in the app only (lost on restart), or stored by obelusd with the session so it survives restarts and reconnects;
- whether it is sent to the agent with the decision, or stays private to the reviewer;
- whether it shows, read-only, on a done session;
- whether it is offered for unified and split views alike (it should be).

Update the spec once decided.

## Acceptance
- [ ] Each file header in a pending review has a Reviewed tickbox
- [ ] Ticking a file collapses it and marks it in the file tree
- [ ] Progress through the files is shown
- [ ] The state lives where the user decided, with a test that it survives what it should survive
- [ ] The spec describes it
