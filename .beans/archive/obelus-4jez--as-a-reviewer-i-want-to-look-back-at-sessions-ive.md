---
# obelus-4jez
title: As a reviewer, I want to look back at sessions I've decided
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-12-02T11:27:49Z
parent: obelus-255b
blocked_by:
    - obelus-k8lt
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (Done section)

## What to build

A Done row anchored to the bottom of the sidebar switches it to a Done view listing decided sessions; they open read-only with their decision and annotations.

## Acceptance criteria

- [x] A decided session appears under Done and opens read-only, showing its decision, comment and annotations
- [x] After a decision, the next pending session is selected
- [x] Verified by committed tests that `nix flake check` runs: a gpui test

## Summary of Changes

- `SessionQueue` lists decided sessions newest decision first (ties by id), counts them and looks up a session's decision; pruned sessions drop out.
- The sidebar gains a Done row anchored to its bottom, which switches it to a Done view (decided sessions with their verdict, a back button to the pending sessions). This replaces the spec's collapsed section at the user's request during acceptance; the spec's GUI section now says so.
- A decided session opens read-only: the decision bar is replaced by the recorded decision (verdict, time, overall comment); recorded annotations sit beneath their lines in a diff (via `LineAnchor::of_recorded`, sharing the path-on-side rule with `LineAnchor::of`) or beneath their block in a markdown doc; ones that cannot be placed are still shown.
- An open decided session closes when it is pruned.
- `annotation_draft` is renamed `annotation`, as it now holds anchors for drafts and recorded annotations.
- gpui tests in `tests/done_view.rs` and `ui::window`, plus UI scenarios `done-offered`, `done-view`, `decided-review-session`, `decided-annotate-session`.
- Follow-up: obelus-azsp (a recorded diff comment on lines outside every hunk is not shown).
