---
# obelus-9eub
title: As a reviewer, I want to comment on lines of a diff
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-12-02T09:52:34Z
parent: obelus-255b
blocked_by:
    - obelus-k8lt
    - obelus-0axh
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Session model (decision annotations), GUI: Obelus.app (review anchoring)

## What to build

Dragging or clicking across line numbers anchors an inline comment to a line range on the old or new side.

## Acceptance criteria

- [x] Each annotation carries `file`, `side` (`old`/`new`), `lines` and the verbatim `quote`
- [x] Verified by committed tests that `nix flake check` runs: a gpui test with simulated drags on both sides, asserting the decision JSON

## Summary of Changes

In a pending review session, a drag or click over line numbers opens a comment box under the last selected line. The box is labelled with the file, side and lines. Its comment goes into the decision as an annotation with `file`, `side`, `lines` and a verbatim `quote`. A blank box follows the next selection, blank comments are left out, and Remove deletes a comment. Comments live in the session's DecisionDraft, so they survive switching sessions, and they lock while the decision is sending. A selection that crosses sides in unified view restarts on the side it crossed into. Only a pointer gesture on line numbers opens a box; keyboard selection does not. For renamed files, `file` is the path on the annotated side, and the spec now says so.

Verified by crates/obelus-app/tests/comment_on_diff.rs (simulated drags on both sides, asserting the decision JSON), plus unit tests for LineAnchor.

Follow-ups: obelus-2mxf, obelus-fus9, obelus-vtsa
