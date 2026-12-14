---
# obelus-pr7y
title: As a reviewer, I want to see the sessions waiting for me
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-29T17:39:26Z
parent: obelus-255b
blocked_by:
    - obelus-c3u2
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (layout, behaviour)

## What to build

Obelus.app connects to `obelusd`, subscribes, and shows pending sessions in a sidebar grouped by repo. This is the first gpui code, so it also brings the app's build into `nix flake check` (settling Metal shader compiler vs runtime shaders).

## Acceptance criteria

- [x] `nix flake check` builds the app and runs its gpui tests
- [x] Pending sessions are listed grouped by `group`, newest first within a group; a session filed while the app runs appears without a restart
- [x] With the daemon stopped, the window shows a disconnected state and recovers when the daemon returns; the app never starts a daemon
- [x] Closing the window leaves the app running
- [x] Verified by committed tests that `nix flake check` runs: gpui headless tests against a real `obelusd` on a temp `OBELUS_HOME`

## Summary of Changes

- **protocol:** `subscribe` answers with `Subscribed { sessions }` (the same summaries as `list`), then streams `Event`s; `Event::Created` is the first event.
- **obelusd:** a private `Queue` module owns the store mutex and a broadcast sender. Every mutation publishes under the lock, and subscribe snapshots under it, so each change reaches a subscriber exactly once. A subscriber is disconnected on lag or on further input. `TestDaemon` gains `stop` and `restart`.
- **obelus-client:** new crate holding the socket client moved out of the CLI, plus `subscribe()` and `Events`.
- **obelus-app:** new gpui-kit 0.11 app built with `runtime_shaders`, so the Nix sandbox needs no Xcode `metal` compiler. `PendingSessions` groups sessions by `group`, newest first, with groups ordered by their newest session. `DaemonLink` runs a background thread that reconnects every 2 s and shows a disconnected state; it never starts a daemon. `QueueWindow` renders the sidebar; closing the window keeps the app running, and reopening reuses the window.
- **Tests:** headless gpui tests against a real `obelusd` (listing and grouping, live updates, empty state, disconnect and recovery, no daemon start, close and reopen), unit tests for grouping, and protocol, daemon and client subscribe tests.
- **Spec:** documents the subscribe snapshot, that the client splits pending from decided, and the group ordering.
- `wgpu` is pinned to 30.0.1 because gpui-fast-wgpu requires exactly that version.
