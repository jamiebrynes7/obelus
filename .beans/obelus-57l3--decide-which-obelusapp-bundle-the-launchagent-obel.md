---
# obelus-57l3
title: Decide which Obelus.app bundle the LaunchAgent obelusd runs from
status: todo
type: task
priority: normal
created_at: 2026-11-30T20:36:56Z
updated_at: 2026-12-09T15:36:27Z
blocked_by:
    - obelus-ehyz
---

Follow-up from obelus-j5fo. With stateVersion >= 25.11, home-manager's targets.darwin.copyApps copies Obelus.app into ~/Applications/Home Manager Apps/, which is the bundle LaunchServices registers. The LaunchAgent from programs.obelus runs obelusd from the /nix/store bundle (package.daemonPath). Notification posting (spec: Packaging and dotfiles integration) assumes obelusd runs from the registered, signed bundle, so the two must be the same bundle.

## Acceptance criteria

- [ ] Settle whether the agent points at the copied app or the store bundle is registered, informed by obelus-ehyz's manual confirmation
- [ ] The home-manager-module flake check asserts the LaunchAgent runs obelusd from the chosen bundle

## Daily-driving install result (2026-12-09, obelus-uaij)

On defiant, the home-manager LaunchAgent runs `obelusd` from the `/nix/store` bundle (`…-obelus-0.1.0/Applications/Obelus.app/Contents/MacOS/obelusd`), while home-manager's copyApps also puts a copy in `~/Applications/Home Manager Apps/`. A session filed with the installed CLI posted a visible banner, so the store bundle works for notifications as installed. This settles the first criterion in favour of the store bundle; the flake-check assertion is still to do.
