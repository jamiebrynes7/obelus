---
# obelus-ax1v
title: Let the palette decide the lightbox region card's elevation
status: todo
type: task
created_at: 2026-12-11T18:06:22Z
updated_at: 2026-12-11T18:06:22Z
parent: obelus-g0or
---

obelus-vfsy declares the theme flat (`shadow: false`), but that only governs gpui-kit widgets. The lightbox's saved-region card sets its own `shadow_md` and paints `theme.background` (`crates/obelus-app/src/ui/lightbox.rs`), so elevation has two deciders and the card does not use the palette's `card` role. Decide whether it is a card (palette `card` role, no shadow) or a floating surface with its own declared elevation.

## Acceptance criteria

- [ ] The lightbox region card's background and elevation come from the palette, not constants in the widget.
