---
# obelus-s1t7
title: Bundle Inter and JetBrains Mono as obelus-app's UI and code fonts
status: todo
type: task
created_at: 2026-12-11T16:27:34Z
updated_at: 2026-12-11T16:27:34Z
parent: obelus-g0or
blocked_by:
    - obelus-vfsy
---

## What to build

Ship Inter (Regular, Medium, SemiBold) and JetBrains Mono (Regular, Medium, SemiBold) inside obelus-app, register them with the text system at startup, and make them the theme's UI and mono font families. Both are SIL OFL; ship their licence texts alongside the font files.

Because the fonts are registered rather than looked up on the system, UI scenario renders should no longer differ across macOS versions; update the producing-ui-evidence skill's note on system fonts if that holds.

## Acceptance criteria

- [ ] UI text renders in Inter and code (diffs, code blocks) in JetBrains Mono, in Obelus.app and in UI scenario renders.
- [ ] The OFL licence texts ship with the fonts.
- [ ] The Obelus.app bundle still passes the bundle-layout check.
- [ ] The producing-ui-evidence skill no longer says renders use system fonts, if they no longer do.
