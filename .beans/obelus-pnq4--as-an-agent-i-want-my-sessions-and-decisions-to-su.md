---
# obelus-pnq4
title: As an agent, I want my sessions and decisions to survive a daemon restart
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-29T18:32:36Z
parent: obelus-255b
blocked_by:
    - obelus-p62k
    - obelus-xn4i
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Store, Error handling

## What to build

Restarting `obelusd` rebuilds its index from the store, so nothing filed or decided is lost.

## Acceptance criteria

- [ ] After a restart, a pending session is still pending and `wait` on a decided session returns its decision
- [ ] A `wait` open while the daemon dies exits 2
- [ ] Verified by committed tests that `nix flake check` runs: an integration test that kills and restarts the daemon mid-scenario
