---
# obelus-60m5
title: Switch CI to nix-quick-install-action
status: in-progress
type: task
created_at: 2026-12-04T17:48:13Z
updated_at: 2026-12-04T17:48:13Z
---

Replace DeterminateSystems/nix-installer-action with nixbuild/nix-quick-install-action (single-user, no daemon) in ci.yml, mirroring jamiebrynes7/dotfiles#499. Install is much faster.

Gotchas:
- the nimbus netrc must be readable by the runner user (no root daemon), else 401s silently become cache misses
- passing nix_conf replaces the action's max-jobs = auto default
- the Linux sandbox/AppArmor fix from dotfiles does not apply: CI here runs on macOS only

## Todo
- [x] Swap the installer in ci.yml
- [x] Write the nimbus netrc to RUNNER_TEMP without sudo
- [ ] PR run substitutes from nimbus rather than building
- [ ] First main run after merge: niks3 reports Push mode: daemon
