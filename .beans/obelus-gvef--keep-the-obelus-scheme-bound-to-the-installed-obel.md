---
# obelus-gvef
title: 'Keep the obelus: scheme bound to the installed Obelus.app'
status: todo
type: task
created_at: 2026-12-08T21:22:04Z
updated_at: 2026-12-08T21:22:04Z
---

Spawned by obelus-xz6e's manual click check. LaunchServices hands `obelus://session/<id>` to any registered bundle claiming `obelus:`. With several `/nix/store` builds registered it chose a stale one, whose app reported a protocol mismatch against the running obelusd; the click only reached the right app once the stale bundles were unregistered (spec: Notifications, spike result). Every home-manager switch leaves the previous build registered, so this recurs for the installed app, not just smoke runs. Related to obelus-57l3 (which bundle the LaunchAgent runs from).

## Acceptance criteria

- [ ] After an upgrade, clicking a notification opens the current Obelus.app, not a previously registered build (e.g. the install unregisters superseded bundles, or registers one stable path)
- [ ] The spec's Packaging section records the rule
