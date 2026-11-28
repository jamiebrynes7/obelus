---
# obelus-pr7y
title: As a reviewer, I want to see the sessions waiting for me
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-28T16:51:58Z
parent: obelus-255b
blocked_by:
    - obelus-c3u2
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (layout, behaviour)

## What to build

Obelus.app connects to `obelusd`, subscribes, and shows pending sessions in a sidebar grouped by repo. This is the first gpui code, so it also brings the app's build into `nix flake check` (settling Metal shader compiler vs runtime shaders).

## Acceptance criteria

- [ ] `nix flake check` builds the app and runs its gpui tests
- [ ] Pending sessions are listed grouped by `group`, newest first within a group; a session filed while the app runs appears without a restart
- [ ] With the daemon stopped, the window shows a disconnected state and recovers when the daemon returns; the app never starts a daemon
- [ ] Closing the window leaves the app running
- [ ] Verified by committed tests that `nix flake check` runs: gpui headless tests against a real `obelusd` on a temp `OBELUS_HOME`
