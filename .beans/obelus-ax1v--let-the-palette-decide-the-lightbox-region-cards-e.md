---
# obelus-ax1v
title: Let the palette decide the lightbox region card's elevation
status: completed
type: task
priority: normal
created_at: 2026-12-11T18:06:22Z
updated_at: 2026-12-15T17:10:09Z
parent: obelus-g0or
---

obelus-vfsy declares the theme flat (`shadow: false`), but that only governs gpui-kit widgets. The lightbox's saved-region card sets its own `shadow_md` and paints `theme.background` (`crates/obelus-app/src/ui/lightbox.rs`), so elevation has two deciders and the card does not use the palette's `card` role. Decide whether it is a card (palette `card` role, no shadow) or a floating surface with its own declared elevation.

## Acceptance criteria

- [x] The lightbox region card's background and elevation come from the palette, not constants in the widget.

## Summary of Changes

The region card is a floating surface, because it sits on top of the image. It now uses gpui-kit's declared floating style, `popover_style`: the palette's `popover`/`popover_foreground` roles, the theme radius, and gpui-kit's popover ring and shadow. This replaces the widget's own `bg(theme.background)` and `shadow_md()`. The theme's `shadow: false` keeps governing in-flow widgets only; floating surfaces (menus, tooltips, and now this card) always float.

The popover draws the only frame. `finished_annotation`, `recorded_annotation` and `AnnotationCard::render` now take a `Frame` (`Card` or `Host`). The lightbox passes `Host`, so a saved or recorded comment no longer paints a second card-role frame inside the popover; the comments column and diffs pass `Card` and are unchanged. An unsaved draft keeps its info border to mark the draft being edited.
