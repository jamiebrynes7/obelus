---
# obelus-9eub
title: As a reviewer, I want to comment on lines of a diff
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-28T16:51:58Z
parent: obelus-255b
blocked_by:
    - obelus-k8lt
    - obelus-0axh
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Session model (decision annotations), GUI: Obelus.app (review anchoring)

## What to build

Dragging or clicking across line numbers anchors an inline comment to a line range on the old or new side.

## Acceptance criteria

- [ ] Each annotation carries `file`, `side` (`old`/`new`), `lines` and the verbatim `quote`
- [ ] Verified by committed tests that `nix flake check` runs: a gpui test with simulated drags on both sides, asserting the decision JSON
