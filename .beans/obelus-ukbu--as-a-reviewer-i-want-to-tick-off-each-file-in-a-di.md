---
# obelus-ukbu
title: As a reviewer, I want to tick off each file in a diff as reviewed
status: completed
type: feature
priority: normal
created_at: 2026-12-03T21:00:09Z
updated_at: 2026-12-05T11:29:06Z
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
- [x] Each file header in a pending review has a Reviewed tickbox
- [x] Ticking a file collapses it and marks it in the file tree
- [x] Progress through the files is shown
- [x] The state lives where the user decided, with a test that it survives what it should survive
- [x] The spec describes it

## Decisions (2026-12-05, with the user)
- State lives in obelus-app only, per session: survives switching sessions, lost on app restart. No protocol or store change.
- Private to the reviewer: not sent with the decision.
- Done sessions show no tickboxes or progress.
- Offered in unified and split views alike.

## Summary of Changes

- ReviewedFiles (crates/obelus-app/src/ui/reviewed_files.rs): the set of paths the reviewer has ticked, with progress counted over distinct paths.
- DecisionDraft holds it per pending session, so ticks survive switching sessions, are dropped once decided, never reach the Ruling, and freeze while the decision is sending.
- Each pending diff's file header gets a small checkbox with a muted eye beside it (tooltip "Reviewed"), chosen by the user from rendered variants in the acceptance pass. Ticking collapses the file, unticking expands it; reviewed files re-collapse when the session's diff is rebuilt on reopen, applied only when that fetch actually shows the session.
- The file tree marks reviewed files with a tick and shows "N / M reviewed" in its top bar; nothing shows on Done sessions.
- Spec updated. Tests: unit tests for ReviewedFiles, the late-fetch guard and the sending freeze; integration tests for unified and split views, surviving a session switch, and Done showing nothing. UI scenarios review-file-tree-files-reviewed and split-diff-files-reviewed.
- Follow-ups: obelus-f4v0 (split non-decision state out of DecisionDraft), and obelus-msfm (agree on what counts as one file of a review).
