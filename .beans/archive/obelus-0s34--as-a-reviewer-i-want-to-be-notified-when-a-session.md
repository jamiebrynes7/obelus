---
# obelus-0s34
title: As a reviewer, I want to be notified when a session arrives
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-12-06T18:08:38Z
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
- [x] A committed smoke script (run on a logged-in Mac with the LaunchAgent up, outside `nix flake check`) files a session and asserts the daemon logged a successful post with notification authorisation granted

## Notes

This is the spec's open feasibility question. If a LaunchAgent-run binary inside the bundle cannot post under the app's identity, stop and take it back to the user; they've said an alternative can be worked out then.

## Summary of Changes

- `NotificationCenterNotifier` (crates/obelusd/src/notification_center.rs) posts through `UNUserNotificationCenter` using objc2-user-notifications and block2. It requests authorisation only while the status is undetermined, adds the request, and logs `posted a notification` or `failed to post a notification` with the session id and the authorisation status, as a word.
- A banner shows the session title over its group, rendered as the session header renders it, and banners are threaded by group. `display_path` moved from obelus-app to obelus-protocol so the daemon and the app share it.
- `main.rs` uses the notifier only when the main bundle has an identifier, because `currentNotificationCenter` needs bundle identity. Outside a bundle it logs that and falls back to `SilentNotifier`. The notifier seam and the daemon test `creating_a_session_notifies_the_reviewer` were already there from obelus-asbj.
- `scripts/smoke/notifications.sh` builds the package, registers the store bundle, runs obelusd from a temporary LaunchAgent, files a session, and asserts a logged post with `authorization=authorized`. On exit it unregisters the bundle and boots the agent out. It passed on this Mac (macOS 27.2.1), and the user saw the banner.
- Also checked by hand: a copy of the bundle that LaunchServices never registered, run from `/tmp`, posted without an ObjC exception.
- Settles obelus-uah3: posting stays on the blocking pool, which the spec now records.

Follow-ups: obelus-ebnc (name the app's two renderings of a group).
