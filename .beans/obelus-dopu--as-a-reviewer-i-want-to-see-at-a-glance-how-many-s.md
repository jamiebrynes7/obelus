---
# obelus-dopu
title: As a reviewer, I want to see at a glance how many sessions are waiting
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-11-28T16:51:58Z
parent: obelus-255b
blocked_by:
    - obelus-pr7y
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (behaviour: Dock badge)

## What to build

While the app runs, its Dock badge shows the pending count.

## Acceptance criteria

- [ ] The count updates on create, decide and prune
- [ ] The badge is cleared when nothing is pending
- [ ] Verified by committed tests that `nix flake check` runs: view-model unit tests of the count, and a gpui test asserting the Dock call through a seam
