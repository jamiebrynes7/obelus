---
# obelus-b3a7
title: 'Spike: can a LaunchAgent obelusd inside Obelus.app post notifications'
status: completed
type: task
priority: normal
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-30T12:47:57Z
parent: obelus-255b
---

The spec requires verifying first that a LaunchAgent-started binary inside the bundle can post notifications under the bundle identity. If not, notifications move to the GUI, which changes the daemon's responsibilities and bundle layout — so settle it before building on either assumption.

## Acceptance criteria

- [ ] A throwaway bundle + LaunchAgent demonstrates posting (or fails to), with the method recorded
- [x] Outcome recorded in the spec (Notifications section), revising it if the fallback is needed

## Summary of Changes

A LaunchAgent-started `obelusd` inside the bundle **can** post notifications under the bundle identity, so the GUI fallback is not needed. This was tested with ad-hoc-signed Swift stand-ins on macOS 27.2, with a person allowing the prompts and clicking the banners. The conditions:

- `obelusd` must be signed with `-i <CFBundleIdentifier>`.
- The bundle must be registered with LaunchServices (not in `/tmp`).

Clicks go back to the process that posted the notification, not to the GUI. So the spec now has `obelusd` handle clicks with a delegate on its main dispatch queue and open `obelus://session/<id>`.

The spec's Notifications, Architecture and Packaging sections are revised and record the method and results. The harness is kept in `docs/spikes/2026-11-30-launchagent-notifications/`.

Follow-ups filed:

- obelus-xz6e: daemon-side click handling, blocks obelus-2ngh.
- obelus-ehyz: signing under Nix, `/nix/store` LaunchServices registration, authorisation surviving upgrades; blocks obelus-0s34.
