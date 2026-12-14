---
# obelus-j5fo
title: As a user, I want obelus running on my Mac without starting anything
status: completed
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-11-30T23:27:32Z
parent: obelus-255b
blocked_by:
    - obelus-pr7y
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Packaging and dotfiles integration (repo side only)

## What to build

The flake's `aarch64-darwin` package ships Obelus.app with `obelusd` inside the bundle, plus the `obelus` CLI. A home-manager module (`programs.obelus.enable`) installs them and runs `obelusd` as a KeepAlive LaunchAgent logging under `~/Library/Logs/obelus/`.

## Acceptance criteria

- [x] A flake check asserts the bundle layout: `obelusd` under the app's `Contents/MacOS`, and the `obelus` URL scheme registered in Info.plist
- [x] A flake check evaluates the home-manager module and asserts the CLI on `PATH`, the installed app, and the LaunchAgent definition (program path, KeepAlive, log paths)
- [x] (deferred to obelus-c56l) Enabling the module in a throwaway home-manager config on a Mac gives a daemon that is up after login

## Notes

The last criterion is a one-time manual confirmation; the two flake checks are the committed verification.

## Summary of Changes

nix/package.nix assembles Obelus.app (bundle id sh.jb7.Obelus, obelus URL scheme, obelus-app as main executable, obelusd in Contents/MacOS, only the CLI in bin) and exposes daemonPath. nix/home-manager.nix is homeModules.default: programs.obelus.enable installs the package and runs obelusd as a KeepAlive LaunchAgent logging to ~/Library/Logs/obelus/obelusd.log. home-manager joins as a flake input; the bundle-layout and home-manager-module flake checks (Python, plistlib) verify both. The version now comes from Cargo.toml, and the spec's Logging section says launchd, not Home, owns obelusd's log file.

The manual after-login confirmation moved to obelus-c56l. Follow-ups: obelus-57l3 (which bundle the agent runs from, blocks obelus-ehyz), obelus-lh2l (KeepAlive restart loop on a held lock).
