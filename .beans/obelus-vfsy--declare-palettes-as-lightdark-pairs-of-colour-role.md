---
# obelus-vfsy
title: Declare palettes as light/dark pairs of colour roles that drive the whole theme
status: todo
type: task
created_at: 2026-12-11T16:27:34Z
updated_at: 2026-12-11T16:27:34Z
parent: obelus-g0or
---

## What to build

A palette is declared in one place as a named light/dark pair. Each side is a complete set of colour roles: background, foreground, card, popover, primary, primary foreground, muted, muted foreground, accent, border, input, sidebar, code background, error, success, warning, info (each with a foreground variant where text sits on it), and whatever else the app's own widgets need.

One function maps a declared side onto every gpui-kit theme slot, so no slot is left at gpui-kit's default. Roles gpui-kit has no slot for (card, code background, …) are read through a `palette(cx)` accessor for the active appearance. Hover and selected list rows derive from the accent role at partial opacity rather than separate colours. Radius is 6 (8 for large surfaces), with no shadows.

The current Obelus palette is the first declaration: today's warm dark greys, plus a light side designed to match them instead of gpui-kit's default light theme. The structure must make adding another palette (e.g. Catppuccin, a neutral grey pair) a single new declaration with no other code change; choosing between palettes in settings is follow-up work, not this ticket.

## Acceptance criteria

- [ ] A palette is a single declaration of a light side and a dark side, each a complete set of named roles; leaving a role out does not compile.
- [ ] Every gpui-kit theme slot obelus-app renders with is set from the palette, in both light and dark.
- [ ] App widgets that need a colour gpui-kit has no slot for read it from `palette(cx)`, not from a constant in the widget.
- [ ] The existing syntax palettes keep working under the new structure.
- [ ] Before/after renders in light and dark show the dark appearance unchanged in character and the light appearance fully designed.
