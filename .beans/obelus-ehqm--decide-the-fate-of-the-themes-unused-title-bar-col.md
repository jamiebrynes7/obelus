---
# obelus-ehqm
title: Decide the fate of the theme's unused title_bar colours
status: todo
type: task
created_at: 2026-12-05T16:00:10Z
updated_at: 2026-12-05T16:00:10Z
---

From the ontological review of obelus-rqqp. `theme.rs` sets `colors.title_bar = SURFACE_RAISED` and `title_bar_border`, and its surface-order test ranks `title_bar` as the "bars" step. Nothing renders gpui-kit's `TitleBar`, so these colours were already unused. obelus-rqqp now makes the window's title bar the unified sidebar and content surface (painted `theme.sidebar` / `theme.background`), which leaves them unused for good.

- [ ] Either retire `title_bar`/`title_bar_border` from the palette and its test, or decide where they should paint
