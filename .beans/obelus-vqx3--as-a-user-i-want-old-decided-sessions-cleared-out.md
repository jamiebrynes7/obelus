---
# obelus-vqx3
title: As a user, I want old decided sessions cleared out automatically
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-11-29T18:32:36Z
parent: obelus-255b
blocked_by:
    - obelus-p62k
    - obelus-asbj
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Store (retention)

## What to build

`obelusd` deletes decided sessions older than 30 days, at startup and once a day.

## Acceptance criteria

- [ ] A decided session older than 30 days is deleted; a pending session of any age is kept
- [ ] Subscribers receive a `pruned` event
- [ ] Verified by committed tests that `nix flake check` runs: daemon tests with an injected clock
