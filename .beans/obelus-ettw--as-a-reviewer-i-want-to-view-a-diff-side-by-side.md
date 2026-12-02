---
# obelus-ettw
title: As a reviewer, I want to view a diff side by side
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-12-02T10:43:36Z
parent: obelus-255b
blocked_by:
    - obelus-9eub
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (split / unified toggle)

## What to build

A toggle switches the diff between split and unified views.

## Acceptance criteria

- [x] Comments made in either mode stay visible and correctly anchored after toggling
- [x] The decision JSON is identical whichever mode the comments were made in
- [x] Verified by committed tests that `nix flake check` runs: a gpui test covering both modes

## Summary of Changes

A Unified | Split button group above the review diff switches gpui-component's `DiffMode`. The mode is window-wide: `QueueWindow::diff_mode` (Unified by default) is the single source, applied to the open diff and to every diff opened after. Annotations anchor on file/side/line, so they follow their lines across modes and the decision JSON does not depend on the mode.

gpui tests in `comment_on_diff.rs` cover commenting in split view (same decision JSON as unified), comments staying beneath their lines across Unified -> Split -> Unified, and the chosen mode carrying over to the next opened session. New UI scenario `split-diff-line-comments`. The spec's "no toolbars" line now names the toggle as its one exception.

Follow-up: obelus-x98y (test toggling on a decided session).
