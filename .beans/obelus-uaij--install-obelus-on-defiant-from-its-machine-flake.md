---
# obelus-uaij
title: Install obelus on defiant from its machine flake
status: completed
type: task
priority: normal
created_at: 2026-12-09T15:31:18Z
updated_at: 2026-12-09T15:36:27Z
parent: obelus-fww2
---

**Spec:** `docs/specs/2026-12-09-daily-driving.md` — Architecture, Components › sys-defiant

## What to build

defiant runs obelus as installed by its machine flake (sys-defiant), not dotfiles: obelus is a flake input of sys-defiant, its home-manager module reaches the user's home-manager config through the `modules` given to `dotfiles.lib.mkDarwin`, and the home config enables `programs.obelus`. plannotator stays installed. The work lands in the sys-defiant repo; this bean tracks it.

## Acceptance criteria

- [x] After switching defiant, `obelus --version` runs from `PATH`
- [x] The `obelusd` LaunchAgent is loaded, and Obelus.app is installed
- [x] A session filed with `obelus annotate` appears in Obelus.app's queue
- [x] `plannotator` still runs
- [x] Whether a notification appeared for that session is recorded on obelus-57l3

## Constraints

- No change to dotfiles, and no change to the lock other machines share
- The obelus input does not follow another nixpkgs

## Summary of Changes

sys-defiant 37ba3dc (`bump flake lock + add obelus`): `obelus` is a flake input (no `nixpkgs.follows`), `obelus.homeModules.default` reaches the user's home-manager imports through a module in `mkDarwin`'s `modules`, and `home.nix` sets `programs.obelus.enable`. dotfiles is untouched.

Verified after `darwin-rebuild switch` on 2026-12-09: `obelus 0.1.0` on `PATH` from `/etc/profiles/per-user/jamiebrynes/bin`; `org.nix-community.home.obelusd` loaded and `obelusd` listening; Obelus.app in `~/Applications/Home Manager Apps/`; `plannotator 0.29.17` still runs. Session `ob-cqi85l` filed with the installed CLI showed in Obelus.app, posted a banner, and its approval reached `obelus wait`.
