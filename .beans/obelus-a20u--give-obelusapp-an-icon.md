---
# obelus-a20u
title: Give Obelus.app an icon
status: completed
type: task
priority: normal
created_at: 2026-12-03T21:55:25Z
updated_at: 2026-12-03T21:57:51Z
---

Obelus.app has no icon. Use the light-square obelus mark (black bar with a square dot above, on a white rounded tile) chosen from the Dock trial.

- [x] Commit the mark as icon.svg at the repo root, the only source of the icon
- [x] Build AppIcon.icns from icon.svg in nix/package.nix and set CFBundleIconFile
- [x] Extend the bundle-layout check to require the icon in the bundle

## Summary of Changes

icon.svg at the repo root holds the light-square obelus mark. nix/package.nix renders it with librsvg at 16 to 1024 px, packs the PNGs into AppIcon.icns with png2icns (iconutil is unavailable in the sandbox), installs it in Contents/Resources and names it in CFBundleIconFile. The bundle-layout check now fails unless that file exists and carries the icns magic.
