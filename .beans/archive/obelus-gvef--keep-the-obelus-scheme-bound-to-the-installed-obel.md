---
# obelus-gvef
title: 'Keep the obelus: scheme bound to the installed Obelus.app'
status: completed
type: task
priority: normal
created_at: 2026-12-08T21:22:04Z
updated_at: 2026-12-13T16:44:51Z
---

Spawned by obelus-xz6e's manual click check. LaunchServices hands `obelus://session/<id>` to any registered bundle claiming `obelus:`. With several `/nix/store` builds registered it chose a stale one, whose app reported a protocol mismatch against the running obelusd; the click only reached the right app once the stale bundles were unregistered (spec: Notifications, spike result). Every home-manager switch leaves the previous build registered, so this recurs for the installed app, not just smoke runs. Related to obelus-57l3 (which bundle the LaunchAgent runs from).

## Acceptance criteria

- [ ] After an upgrade, clicking a notification opens the current Obelus.app, not a previously registered build (e.g. the install unregisters superseded bundles, or registers one stable path)
- [x] The spec's Packaging section records the rule

## Summary of Changes

- `nix/package.nix`: new passthru `appPath` (`Applications/Obelus.app`), from the same binding as `daemonPath`.
- `nix/home-manager.nix`: activation step `registerObelusApp` unregisters (`lsregister -u`) every existing, non-symlinked `/nix/store/*/Applications/Obelus.app` other than the installed package's (it warns and carries on if one fails), then registers the installed bundle (`lsregister -f`, which fails the switch if it fails). Each switch unregisters the build it replaces while that build still exists, so only the current build claims `obelus:` from the store.
- Checks: `home-manager-module` pins the sweep's guards, the warn-on-failure unregister and the register-last order; `bundle-layout` pins `appPath`, since the sweep finds earlier builds by it.
- Spec Packaging section records the rule, narrows obelus-57l3's remaining question to where the LaunchAgent runs `obelusd` from, and notes the copyApps copy and the smoke script's temporary registration.
