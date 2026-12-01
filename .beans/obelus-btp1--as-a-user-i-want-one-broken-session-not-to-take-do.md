---
# obelus-btp1
title: As a user, I want one broken session not to take down the queue
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-12-01T12:34:17Z
parent: obelus-255b
blocked_by:
    - obelus-c3u2
    - obelus-pnq4
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Store, Error handling (corrupt directory, mid-write crash)

## What to build

At startup, `obelusd` tolerates damage in the store.

## Acceptance criteria

- [x] A session directory that fails to parse is logged, skipped, and left on disk; the other sessions load
- [x] Stray temp files from an interrupted write are removed
- [x] Verified by committed tests that `nix flake check` runs: daemon tests that seed a corrupt directory and a stray temp file before startup

## Summary of Changes

`Store::open` now removes stray `.staging-*` entries left by an interrupted atomic write: at the top of `sessions/`, and inside a session directory once that session has loaded. A session that fails to load is logged, skipped and left exactly as it was, staging files included, so it can be inspected. Only failing to list `sessions/` is fatal; an unreadable entry, or one that cannot be removed, is logged. `Store::open` takes the `InstanceLock` as proof, because it now deletes files a running daemon could be writing.

Tests: daemon tests in `crates/obelusd/tests/connection.rs` seed a corrupt session directory, and stray staging from an interrupted create and decide, before a restart. Store unit tests cover a corrupt decision dropping the session rather than reopening it as pending.

Follow-up: obelus-22hp (spec wording for staging).
