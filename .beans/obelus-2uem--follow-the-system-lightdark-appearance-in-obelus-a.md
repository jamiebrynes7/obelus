---
# obelus-2uem
title: Follow the system light/dark appearance in obelus-app
status: todo
type: task
created_at: 2026-12-02T13:09:36Z
updated_at: 2026-12-02T13:09:36Z
parent: obelus-255b
---

obelus-app never follows the system appearance: nothing in `crates/obelus-app/src` syncs the theme, so the window is always light. Set the gpui-kit theme from the window appearance when the window opens and on `observe_window_appearance`.

draftmux reads dark mode from `NSApplication.effectiveAppearance` matched against Aqua/DarkAqua because gpui reports the Increase Contrast variants as light (draftmux `crates/ui/src/system.rs:49-66`); check whether gpui-kit has the same gap.

- [ ] Theme follows light/dark at open and when the system appearance changes
- [ ] `ui-scenarios` can render a dark variant, with renders of the main scenarios in both appearances
