---
# obelus-uaij
title: Install obelus on defiant from its machine flake
status: todo
type: task
created_at: 2026-12-09T15:31:18Z
updated_at: 2026-12-09T15:31:18Z
parent: obelus-fww2
---

**Spec:** `docs/specs/2026-12-09-daily-driving.md` — Architecture, Components › sys-defiant

## What to build

defiant runs obelus as installed by its machine flake (sys-defiant), not dotfiles: obelus is a flake input of sys-defiant, its home-manager module reaches the user's home-manager config through the `modules` given to `dotfiles.lib.mkDarwin`, and the home config enables `programs.obelus`. plannotator stays installed. The work lands in the sys-defiant repo; this bean tracks it.

## Acceptance criteria

- [ ] After switching defiant, `obelus --version` runs from `PATH`
- [ ] The `obelusd` LaunchAgent is loaded, and Obelus.app is installed
- [ ] A session filed with `obelus annotate` appears in Obelus.app's queue
- [ ] `plannotator` still runs
- [ ] Whether a notification appeared for that session is recorded on obelus-57l3

## Constraints

- No change to dotfiles, and no change to the lock other machines share
- The obelus input does not follow another nixpkgs
