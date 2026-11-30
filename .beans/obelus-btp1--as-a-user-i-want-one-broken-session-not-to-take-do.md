---
# obelus-btp1
title: As a user, I want one broken session not to take down the queue
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-11-30T15:05:41Z
parent: obelus-255b
blocked_by:
    - obelus-c3u2
    - obelus-pnq4
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Store, Error handling (corrupt directory, mid-write crash)

## What to build

At startup, `obelusd` tolerates damage in the store.

## Acceptance criteria

- [ ] A session directory that fails to parse is logged, skipped, and left on disk; the other sessions load
- [ ] Stray temp files from an interrupted write are removed
- [ ] Verified by committed tests that `nix flake check` runs: daemon tests that seed a corrupt directory and a stray temp file before startup
