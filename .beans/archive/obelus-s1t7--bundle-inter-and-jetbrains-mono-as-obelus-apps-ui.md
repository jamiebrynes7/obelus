---
# obelus-s1t7
title: Bundle Inter and JetBrains Mono as obelus-app's UI and code fonts
status: completed
type: task
priority: normal
created_at: 2026-12-11T16:27:34Z
updated_at: 2026-12-15T15:56:52Z
parent: obelus-g0or
blocked_by:
    - obelus-vfsy
---

## What to build

Ship Inter (Regular, Medium, SemiBold) and JetBrains Mono (Regular, Medium, SemiBold) inside obelus-app, register them with the text system at startup, and make them the theme's UI and mono font families. Both are SIL OFL; ship their licence texts alongside the font files.

Because the fonts are registered rather than looked up on the system, UI scenario renders should no longer differ across macOS versions; update the producing-ui-evidence skill's note on system fonts if that holds.

## Acceptance criteria

- [x] UI text renders in Inter and code (diffs, code blocks) in JetBrains Mono, in Obelus.app and in UI scenario renders.
- [x] The OFL licence texts ship with the fonts.
- [x] The Obelus.app bundle still passes the bundle-layout check.
- [x] The producing-ui-evidence skill no longer says renders use system fonts, if they no longer do.

## Summary of Changes

- `nix/fonts.nix` collects Inter and JetBrains Mono (Regular, Medium, SemiBold and Bold, each with its italic) from nixpkgs' `inter.src` and `jetbrains-mono.src`, plus both OFL texts. The flake exports the directory as `OBELUS_APP_FONTS` to the crane build and the devShell.
- `theme/fonts.rs` embeds the 16 faces with `include_bytes!`; `theme::install` registers them and then installs the palette, and the theme names Inter and JetBrains Mono as its UI and mono families.
- Italic and Bold go beyond the bean's three weights: without them, markdown emphasis and italic syntax comments rendered upright, and markdown bold fell back to SemiBold.
- Obelus.app ships the licences in `Contents/Resources/FontLicences`; the bundle-layout check asserts both are the SIL OFL.
- `tests/bundled_fonts.rs` (harness = false, since the macOS platform needs the main thread) checks that every bundled face resolves to its own font in the theme's families.
- The producing-ui-evidence skill and the UI-evidence spec no longer say renders use system fonts.
