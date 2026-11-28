---
# obelus-j5fo
title: As a user, I want obelus running on my Mac without starting anything
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:58Z
updated_at: 2026-11-28T16:51:58Z
parent: obelus-255b
blocked_by:
    - obelus-pr7y
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Packaging and dotfiles integration (repo side only)

## What to build

The flake's `aarch64-darwin` package ships Obelus.app with `obelusd` inside the bundle, plus the `obelus` CLI. A home-manager module (`programs.obelus.enable`) installs them and runs `obelusd` as a KeepAlive LaunchAgent logging under `~/Library/Logs/obelus/`.

## Acceptance criteria

- [ ] A flake check asserts the bundle layout: `obelusd` under the app's `Contents/MacOS`, and the `obelus` URL scheme registered in Info.plist
- [ ] A flake check evaluates the home-manager module and asserts the CLI on `PATH`, the installed app, and the LaunchAgent definition (program path, KeepAlive, log paths)
- [ ] Enabling the module in a throwaway home-manager config on a Mac gives a daemon that is up after login

## Notes

The last criterion is a one-time manual confirmation; the two flake checks are the committed verification.
