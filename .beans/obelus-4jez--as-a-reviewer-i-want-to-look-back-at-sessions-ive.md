---
# obelus-4jez
title: As a reviewer, I want to look back at sessions I've decided
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-28T16:51:58Z
parent: obelus-255b
blocked_by:
    - obelus-k8lt
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (Done section)

## What to build

A collapsed Done section below the queue lists decided sessions; they open read-only with their decision and annotations.

## Acceptance criteria

- [ ] A decided session appears under Done and opens read-only, showing its decision, comment and annotations
- [ ] After a decision, the next pending session is selected
- [ ] Verified by committed tests that `nix flake check` runs: a gpui test
