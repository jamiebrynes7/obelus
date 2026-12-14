---
# obelus-vfsy
title: Declare palettes as light/dark pairs of colour roles that drive the whole theme
status: completed
type: task
priority: normal
created_at: 2026-12-11T16:27:34Z
updated_at: 2026-12-11T18:06:33Z
parent: obelus-g0or
---

## What to build

A palette is declared in one place as a named light/dark pair. Each side is a complete set of colour roles: background, foreground, card, popover, primary, primary foreground, muted, muted foreground, accent, border, input, sidebar, code background, error, success, warning, info (each with a foreground variant where text sits on it), and whatever else the app's own widgets need.

One function maps a declared side onto every gpui-kit theme slot, so no slot is left at gpui-kit's default. Roles gpui-kit has no slot for (card, code background, …) are read through a `palette(cx)` accessor for the active appearance. Hover and selected list rows derive from the accent role at partial opacity rather than separate colours. Radius is 6 (8 for large surfaces), with no shadows.

The current Obelus palette is the first declaration: today's warm dark greys, plus a light side designed to match them instead of gpui-kit's default light theme. The structure must make adding another palette (e.g. Catppuccin, a neutral grey pair) a single new declaration with no other code change; choosing between palettes in settings is follow-up work, not this ticket.

## Acceptance criteria

- [x] A palette is a single declaration of a light side and a dark side, each a complete set of named roles; leaving a role out does not compile.
- [x] Every gpui-kit theme slot obelus-app renders with is set from the palette, in both light and dark.
- [x] App widgets that need a colour gpui-kit has no slot for read it from `palette(cx)`, not from a constant in the widget.
- [x] The existing syntax palettes keep working under the new structure.
- [x] Before/after renders in light and dark show the dark appearance unchanged in character and the light appearance fully designed.

## Summary of Changes

`theme.rs` becomes `theme/`. `palette.rs` defines a `Palette`: a name plus a light and a dark `ColourRoles`. Each side is a struct literal of every colour role, its `SyntaxRoles`, and whether status buttons are `Tinted` or `Solid`, so a missing role does not compile. `obelus.rs` declares `OBELUS`. The dark side keeps today's warm greys and gpui-kit's dark status hues. The light side is new: warm off-whites that match the dark greys.

`slots.rs` maps one side onto every gpui-kit `ThemeConfigColors` slot, including the private `base.*` hues through a serde round trip. It also maps the editor colours and the syntax styles, and sets radius 6/8, no shadow and 14px body text in the config, so they survive a registry reload. A test fails if any slot serializes as unset.

Hovered rows are the accent at 60%. Selected rows are the foreground at 12%, because gpui-kit caps selected-row alpha at 20%, which makes an accent-derived selection invisible. The sidebar rows now use those same slots.

`roles(cx)` returns the active side for colours gpui-kit has no slot for: the saved comment card reads `card`, and the verdict button divider reads `status_buttons` instead of checking dark mode. The light-mode button override and the darkened light warning are gone.

`change_colors` now maps all four file-change kinds.

Follow-ups: obelus-qjqs, obelus-tq68, obelus-ax1v.
