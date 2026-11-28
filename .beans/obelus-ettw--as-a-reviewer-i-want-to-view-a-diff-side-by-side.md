---
# obelus-ettw
title: As a reviewer, I want to view a diff side by side
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-28T16:51:58Z
parent: obelus-255b
blocked_by:
    - obelus-9eub
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (split / unified toggle)

## What to build

A toggle switches the diff between split and unified views.

## Acceptance criteria

- [ ] Comments made in either mode stay visible and correctly anchored after toggling
- [ ] The decision JSON is identical whichever mode the comments were made in
- [ ] Verified by committed tests that `nix flake check` runs: a gpui test covering both modes
