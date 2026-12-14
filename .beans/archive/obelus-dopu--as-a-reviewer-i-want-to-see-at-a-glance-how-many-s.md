---
# obelus-dopu
title: As a reviewer, I want to see at a glance how many sessions are waiting
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-12-01T11:40:09Z
parent: obelus-255b
blocked_by:
    - obelus-pr7y
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (behaviour: Dock badge)

## What to build

While the app runs, its Dock badge shows the pending count.

## Acceptance criteria

- [x] The count updates on create and on resubscribe (decide is handed to obelus-k8lt; pending sessions are never pruned, so prune cannot change it)
- [x] The badge is cleared when nothing is pending
- [x] Verified by committed tests that `nix flake check` runs: view-model unit tests of the count, and a gpui test asserting the Dock call through a seam

## Summary of Changes

- `SessionQueue::pending_count` counts through the same `pending()` iterator as the sidebar, so when deciding lands (obelus-k8lt) the badge follows it with no further change.
- New `dock` module: a `DockBadge` seam, `badge_label` (no badge at zero), and `follow_pending_count`, which observes the queue and calls the Dock only when the label changes. `AppKitDock` sets `NSApp.dockTile.badgeLabel` via objc2-app-kit (new direct deps, approved; already in the lockfile through gpui).
- `start` stays free of platform calls; `main` calls `follow_pending_count_in_dock` after it, so the integration tests and UI scenarios never touch the real Dock.
- While obelusd is unreachable the badge keeps the last-known count. Only this app decides sessions and pending sessions are never pruned, so a stale count can only be low, never too high.
- Scope narrowed with the user: decide is handed to obelus-k8lt (its acceptance criterion now covers the badge); prune cannot change the pending count.
- Tests: queue count unit tests, badge label unit tests, and gpui tests through a recording fake, including one that goes through `Link::relay` end to end.
