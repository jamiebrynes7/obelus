---
# obelus-ehyz
title: Confirm the installed Obelus.app can post notifications
status: todo
type: task
priority: normal
created_at: 2026-11-30T12:45:31Z
updated_at: 2026-11-30T12:47:43Z
parent: obelus-255b
blocking:
    - obelus-0s34
blocked_by:
    - obelus-j5fo
---

Follow-up from spike obelus-b3a7 (spec: Packaging and dotfiles integration). Posting needs `obelusd` signed with identifier == the bundle's `CFBundleIdentifier` and the bundle registered with LaunchServices; the spike never tested a bundle whose real path is in `/nix/store`.

## Acceptance criteria

- [ ] The flake build signs `obelusd` with `-i <bundle id>` after nixpkgs' darwin fixup (which re-signs binaries), using a `codesign` that supports `-i`
- [ ] The bundle-layout flake check asserts `obelusd`'s code-signing identifier equals the bundle's `CFBundleIdentifier`
- [ ] On a Mac with the home-manager module enabled, the installed app is registered with LaunchServices and the LaunchAgent `obelusd` posts a visible notification (manual, recorded in the bean; the harness is in `docs/spikes/2026-11-30-launchagent-notifications/`)
- [ ] After a second build is installed, the LaunchAgent still posts without a new permission prompt (the spike showed re-signing keeps authorisation, not a rebuild or new store path)
- [ ] If a `/nix/store` bundle does not register, the install location is changed (e.g. a copy into `~/Applications`) and the spec updated
