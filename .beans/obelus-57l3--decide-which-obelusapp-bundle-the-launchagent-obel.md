---
# obelus-57l3
title: Decide which Obelus.app bundle the LaunchAgent obelusd runs from
status: todo
type: task
priority: normal
created_at: 2026-11-30T20:36:56Z
updated_at: 2026-12-06T17:35:03Z
blocked_by:
    - obelus-ehyz
---

Follow-up from obelus-j5fo. With stateVersion >= 25.11, home-manager's targets.darwin.copyApps copies Obelus.app into ~/Applications/Home Manager Apps/, which is the bundle LaunchServices registers. The LaunchAgent from programs.obelus runs obelusd from the /nix/store bundle (package.daemonPath). Notification posting (spec: Packaging and dotfiles integration) assumes obelusd runs from the registered, signed bundle, so the two must be the same bundle.

## Acceptance criteria

- [ ] Settle whether the agent points at the copied app or the store bundle is registered, informed by obelus-ehyz's manual confirmation
- [ ] The home-manager-module flake check asserts the LaunchAgent runs obelusd from the chosen bundle
