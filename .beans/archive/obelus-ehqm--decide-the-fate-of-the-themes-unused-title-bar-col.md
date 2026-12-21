---
# obelus-ehqm
title: Decide the fate of the theme's unused title_bar colours
status: scrapped
type: task
priority: normal
created_at: 2026-12-05T16:00:10Z
updated_at: 2026-12-16T15:04:46Z
---

From the ontological review of obelus-rqqp. `theme.rs` sets `colors.title_bar = SURFACE_RAISED` and `title_bar_border`, and its surface-order test ranks `title_bar` as the "bars" step. Nothing renders gpui-kit's `TitleBar`, so these colours were already unused. obelus-rqqp now makes the window's title bar the unified sidebar and content surface (painted `theme.sidebar` / `theme.background`), which leaves them unused for good.

- [ ] Either retire `title_bar`/`title_bar_border` from the palette and its test, or decide where they should paint

## Reasons for Scrapping

The theme now lives in `crates/obelus-app/src/theme/slots.rs`, which maps the palette's colour roles onto every gpui-kit slot. `every_palette_sets_every_colour_slot_including_the_private_base_hues` holds that every slot is set, so retiring `title_bar`/`title_bar_border` would make them the only exception to that rule. They stay mapped to `raised`/`border` like the other slots obelus doesn't render (`status_bar`, `tab_bar`). The surface-order tests no longer rank `title_bar`, so the stale 'bars' step the bean describes is already gone. The user chose to scrap the bean rather than repoint or unset the slots.
