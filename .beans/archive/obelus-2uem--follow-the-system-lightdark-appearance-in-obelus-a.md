---
# obelus-2uem
title: Follow the system light/dark appearance in obelus-app
status: completed
type: task
priority: normal
created_at: 2026-12-02T13:09:36Z
updated_at: 2026-12-03T10:32:00Z
parent: obelus-255b
---

obelus-app never follows the system appearance: nothing in `crates/obelus-app/src` syncs the theme, so the window is always light. Set the gpui-kit theme from the window appearance when the window opens and on `observe_window_appearance`.

draftmux reads dark mode from `NSApplication.effectiveAppearance` matched against Aqua/DarkAqua because gpui reports the Increase Contrast variants as light (draftmux `crates/ui/src/system.rs:49-66`); check whether gpui-kit has the same gap.

- [x] Theme follows light/dark at open and when the system appearance changes
- [x] `ui-scenarios` can render a dark variant, with renders of the main scenarios in both appearances

## Summary of Changes

- `Config` gains `appearance: Appearance` (`System` | `Fixed(ThemeMode)`); `Config::new` uses `System`. `start` resolves it to an `AppearanceSource`; `System` reads `NSApplication.effectiveAppearance` best-matched against Aqua/DarkAqua (main thread only), because gpui reports the Increase Contrast variants as light.
- The queue window applies the theme when it opens and again on `observe_window_appearance`.
- `ui-scenarios` takes `--appearance light|dark`; the harness passes `Appearance::Fixed`. The producing-ui-evidence skill and the ui-evidence spec say so.
- Tests: the Aqua/DarkAqua/Increase Contrast mapping is unit-tested; a fixed dark config opens the window dark. gpui's headless platform cannot simulate a window appearance change, so the observer path has no automated test.
