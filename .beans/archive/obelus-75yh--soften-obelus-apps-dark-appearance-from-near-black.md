---
# obelus-75yh
title: Soften obelus-app's dark appearance from near-black to grey
status: completed
type: task
priority: normal
created_at: 2026-12-03T20:58:58Z
updated_at: 2026-12-03T22:14:54Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

Since obelus-2uem the app follows the system appearance, but in dark mode it is too black. It should be a softer grey, taking inspiration from Paseo's dark theme (the agent workspace app the user runs alongside obelus).

Today obelus-app takes gpui-kit's built-in dark palette unchanged: crates/obelus-app/src/appearance/ only chooses a `gpui_kit::component::ThemeMode`. Softening it means overriding the theme's background, surface, border and muted-text colours for dark mode in one place. Check what gpui-kit's theme lets an app override before building anything.

Get Paseo's dark palette from its source or by sampling a screenshot, and ask the user for one if that isn't enough. Aim for the same feel, not a copy: layered greys for the window, sidebar, panels and cards; borders that still separate them; text and diff added/removed colours that keep their contrast on the lighter background. Light mode is unchanged.

## Acceptance
- [x] Dark mode backgrounds are grey rather than near-black, in the spirit of Paseo's dark theme
- [x] Sidebar, content, header, cards and the diff stay distinguishable from each other
- [x] Text and diff colours keep readable contrast
- [x] The overrides live in one place
- [x] Before and after dark UI scenario renders (`--appearance dark`) for the queue, a diff and a document, accepted by the user

## Summary of Changes

Dark mode now follows Paseo's "claude" warm-grey palette (chosen by the user): sidebar #1a1918, window #1f1f1e, bars #262523, cards and selection #2f2d2b, borders #36332f, muted text #ada9a5. A new `theme` module in obelus-app clones gpui-kit's registered dark ThemeConfig, overrides its surface, border and muted colours plus the code-block editor background, renames it "Obelus Dark" so the theme registry's observer cannot swap the stock theme back in, and installs it as the dark theme at start. The light-mode button fill and body font size moved there from app.rs, so every theme override lives in one module. Light mode is unchanged (light renders identical before and after). Dark before/after renders accepted by the user. Verdict colours (other-verdicts, request-changes-staged, dismiss-staged, decided-review-session) were checked in dark mode and accepted by the user. Follow-up: obelus-t155.
