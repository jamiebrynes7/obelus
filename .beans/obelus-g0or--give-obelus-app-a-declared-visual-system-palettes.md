---
# obelus-g0or
title: 'Give obelus-app a declared visual system: palettes, type scale, bundled fonts'
status: todo
type: epic
created_at: 2026-12-11T16:27:05Z
updated_at: 2026-12-11T16:27:05Z
---

**Goal:** obelus-app's look comes from a few declared sources instead of scattered overrides: a palette declared once as a light/dark pair of named colour roles, a fixed type scale, and bundled UI and code fonts. Diffs and small list pieces then build on those.

**Testing seam:** UI scenarios rendered with the producing-ui-evidence skill, in light and dark, before and after each ticket; plus unit tests on the palette → theme mapping.

The palette ticket goes first: the others read its roles. The type scale is independent of it.
