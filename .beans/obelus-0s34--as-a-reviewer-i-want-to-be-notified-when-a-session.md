---
# obelus-0s34
title: As a reviewer, I want to be notified when a session arrives
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-11-29T18:32:36Z
parent: obelus-255b
blocked_by:
    - obelus-j5fo
    - obelus-b3a7
    - obelus-asbj
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Notifications

## What to build

Filing a session makes the LaunchAgent-run `obelusd` post a macOS notification (title + group), whether or not the app is running. The app is never raised or focused.

## Acceptance criteria

- [ ] `create` posts a notification through a notifier seam, asserted in daemon tests
- [ ] A committed smoke script (run on a logged-in Mac with the LaunchAgent up, outside `nix flake check`) files a session and asserts the daemon logged a successful post with notification authorisation granted

## Notes

This is the spec's open feasibility question. If a LaunchAgent-run binary inside the bundle cannot post under the app's identity, stop and take it back to the user; they've said an alternative can be worked out then.
