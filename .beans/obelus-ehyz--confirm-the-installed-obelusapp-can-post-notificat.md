---
# obelus-ehyz
title: Confirm the installed Obelus.app can post notifications
status: completed
type: task
priority: normal
created_at: 2026-11-30T12:45:31Z
updated_at: 2026-12-06T17:45:47Z
parent: obelus-255b
blocking:
    - obelus-0s34
blocked_by:
    - obelus-j5fo
---

Follow-up from spike obelus-b3a7 (spec: Packaging and dotfiles integration). Posting needs `obelusd` signed with identifier == the bundle's `CFBundleIdentifier` and the bundle registered with LaunchServices; the spike never tested a bundle whose real path is in `/nix/store`.

## Acceptance criteria

- [x] The flake build signs `obelusd` with `-i <bundle id>` after nixpkgs' darwin fixup (which re-signs binaries), using a `codesign` that supports `-i`
- [x] The bundle-layout flake check asserts `obelusd`'s code-signing identifier equals the bundle's `CFBundleIdentifier`
- [x] A bundle whose real path is in `/nix/store`, registered with LaunchServices, has a LaunchAgent-run daemon (the spike harness standing in for `obelusd`, which cannot post until obelus-0s34) post a visible notification (manual, recorded in the bean; the harness is in `docs/spikes/2026-11-30-launchagent-notifications/`)
- [x] After a rebuilt daemon is run from a new store path, the LaunchAgent still posts without a new permission prompt (the spike showed re-signing keeps authorisation, not a rebuild or new store path)
- [x] If a `/nix/store` bundle does not register, the install location is changed (e.g. a copy into `~/Applications`) and the spec updated (it registers; which bundle the install registers is left to obelus-57l3)

## Summary of Changes

- `nix/package.nix` signs `obelusd` in `postFixup` with nixpkgs' sigtool `codesign --identifier sh.jb7.Obelus`. crane's postInstall hook re-signs every file it rewrites, leaving obelusd ad-hoc signed as `obelusd`; postFixup runs after that and after stripping.
- `nix/checks/bundle-layout.py` parses obelusd's embedded code directory and asserts its identifier equals `CFBundleIdentifier`, after checking its SHA-256 page hashes so a binary changed after signing fails too. It fails against the previous build.

## Manual confirmation (2026-12-06, macOS 27.2.1)

The real obelusd cannot post yet: its notifier lands in obelus-0s34, and the home-manager module is not enabled on this Mac. With the user's agreement, criteria 3 and 4 were confirmed with the spike harness (`notify.swift` as the daemon) instead. Each bundle was put in `/nix/store` with `nix store add-path`, registered with `lsregister -f` on its store path, and run from a LaunchAgent pointing into the store:

- Build 1: LaunchServices registered the store path, the permission prompt appeared, and once it was allowed the banner was visible (`authorizationStatus=2`, delivered).
- Build 2: a new store path with the same daemon binary posted without a prompt.
- Builds 3 and 4: new store paths with rebuilt daemons (new CDHash) posted without a prompt, and the user saw the banner.

A `/nix/store` bundle registers, so the install location is unchanged. The spec's Packaging section and Notifications spike result record this, and the spike README has the store-path steps. The spike's bundles were sealed with Apple's `codesign` after the daemon was signed, while the package re-signs only `obelusd`, with sigtool. Confirming that the packaged, LaunchAgent-run obelusd posts is left to obelus-0s34's smoke script.
