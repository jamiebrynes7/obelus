---
# obelus-1c4s
title: Draw diff line selection from the theme instead of a fixed blue
status: todo
type: task
created_at: 2026-12-18T11:25:36Z
updated_at: 2026-12-18T11:25:36Z
---

Found by the ontological review of obelus-j6rw (unread markers).

obelus-diff paints line selection with gpui-kit's fixed `blue()` colour rather than a theme colour, so it ignores the app's palette in both appearances. The app now has a `blue` palette role that gpui-kit's `base.blue` slot follows, so there are three "blues" (the fixed constant, the palette role, the slot) and only two of them follow the theme.

## Acceptance criteria

- [ ] Diff line selection takes its colour from the theme, not a fixed constant
- [ ] The selection is drawn the same as today in light and dark (UI evidence of a selection in both)
