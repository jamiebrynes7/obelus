---
# obelus-k8lt
title: As a reviewer, I want to decide a session
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-12-01T11:33:15Z
parent: obelus-255b
blocked_by:
    - obelus-p62k
    - obelus-pr7y
    - obelus-69nb
    - obelus-lfky
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (bottom bar), Data flow

## What to build

An overall comment field plus Approve, Request changes and Dismiss, for any session kind. The decision reaches whoever is waiting.

## Acceptance criteria

- [ ] Each button sends the matching decision with the overall comment, and a concurrently running `obelus wait` prints it
- [ ] The decided session leaves the pending list, and the Dock badge count drops with it (obelus-dopu)
- [ ] Verified by committed tests that `nix flake check` runs: a gpui test with simulated clicks and a real CLI `wait` whose JSON is asserted
