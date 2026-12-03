---
# obelus-75yh
title: Soften obelus-app's dark appearance from near-black to grey
status: todo
type: task
priority: normal
created_at: 2026-12-03T20:58:58Z
updated_at: 2026-12-03T20:58:58Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

Since obelus-2uem the app follows the system appearance, but in dark mode it is too black. It should be a softer grey, taking inspiration from Paseo's dark theme (the agent workspace app the user runs alongside obelus).

Today obelus-app takes gpui-kit's built-in dark palette unchanged: crates/obelus-app/src/appearance/ only chooses a `gpui_kit::component::ThemeMode`. Softening it means overriding the theme's background, surface, border and muted-text colours for dark mode in one place. Check what gpui-kit's theme lets an app override before building anything.

Get Paseo's dark palette from its source or by sampling a screenshot, and ask the user for one if that isn't enough. Aim for the same feel, not a copy: layered greys for the window, sidebar, panels and cards; borders that still separate them; text and diff added/removed colours that keep their contrast on the lighter background. Light mode is unchanged.

## Acceptance
- [ ] Dark mode backgrounds are grey rather than near-black, in the spirit of Paseo's dark theme
- [ ] Sidebar, content, header, cards and the diff stay distinguishable from each other
- [ ] Text and diff colours keep readable contrast
- [ ] The overrides live in one place
- [ ] Before and after dark UI scenario renders (`--appearance dark`) for the queue, a diff and a document, accepted by the user
