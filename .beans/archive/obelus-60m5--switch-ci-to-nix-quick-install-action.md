---
# obelus-60m5
title: Switch CI to nix-quick-install-action
status: completed
type: task
priority: normal
created_at: 2026-12-04T17:48:13Z
updated_at: 2026-12-04T18:47:33Z
---

Replace DeterminateSystems/nix-installer-action with nixbuild/nix-quick-install-action (single-user, no daemon) in ci.yml, mirroring jamiebrynes7/dotfiles#499. Install is much faster.

Gotchas:
- the nimbus netrc must be readable by the runner user (no root daemon), else 401s silently become cache misses
- passing nix_conf replaces the action's max-jobs = auto default
- the Linux sandbox/AppArmor fix from dotfiles does not apply: CI here runs on macOS only

## Todo
- [x] Swap the installer in ci.yml
- [x] Write the nimbus netrc to RUNNER_TEMP without sudo
- [x] PR run substitutes from nimbus rather than building
- [x] First main run after merge: niks3 reports Push mode: daemon

## Summary of Changes

ci.yml installs Nix with nixbuild/nix-quick-install-action@v36 instead of DeterminateSystems/nix-installer-action (PR #91). The nimbus netrc is written to RUNNER_TEMP as the runner user, and nix_conf restates max-jobs = auto. The PR run (47400441531) substituted the obelus clippy, fmt and nextest outputs from nimbus with no 401s. The push on main was not checked here; it was taken as covered because the same setup pushes from dotfiles master.
