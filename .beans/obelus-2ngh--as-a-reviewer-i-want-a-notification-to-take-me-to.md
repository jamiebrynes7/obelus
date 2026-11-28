---
# obelus-2ngh
title: As a reviewer, I want a notification to take me to its session
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-11-28T16:51:58Z
parent: obelus-255b
blocked_by:
    - obelus-0s34
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Notifications, GUI: Obelus.app (`obelus://` URL)

## What to build

Clicking a notification opens the app on that session via `obelus://session/<id>`.

## Acceptance criteria

- [ ] Handling an `obelus://session/<id>` URL selects that session, launching the app if needed
- [ ] Notifications carry the session's URL
- [ ] Verified by committed tests that `nix flake check` runs: a gpui test of URL handling; scheme registration is covered by the bundle-layout check
