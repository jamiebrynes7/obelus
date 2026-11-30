---
# obelus-b3a7
title: 'Spike: can a LaunchAgent obelusd inside Obelus.app post notifications'
status: todo
type: task
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-29T18:32:30Z
parent: obelus-255b
---

The spec requires verifying first that a LaunchAgent-started binary inside the bundle can post notifications under the bundle identity. If not, notifications move to the GUI, which changes the daemon's responsibilities and bundle layout — so settle it before building on either assumption.

## Acceptance criteria

- [ ] A throwaway bundle + LaunchAgent demonstrates posting (or fails to), with the method recorded
- [ ] Outcome recorded in the spec (Notifications section), revising it if the fallback is needed
