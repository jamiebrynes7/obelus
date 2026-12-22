---
# obelus-an2a
title: Warm fallback fonts before their glyphs scroll into view
status: todo
type: task
created_at: 2026-12-22T19:01:40Z
updated_at: 2026-12-22T19:01:40Z
---

The first time a glyph that needs a fallback font (e.g. an emoji such as 🖼️) scrolls into view, shaping it takes about 4ms inside prepaint while macOS looks up the font. Measured headlessly: 4.18ms for one emoji piece, an 8.9ms frame, the worst frame in any diff scroll run. Once per process, but an over-budget frame is what can latch the Metal drawables (obelus-2oxv), so it is worth moving off the frame path.

Approach: when a patch is loaded (or in the background), shape a probe string covering the scripts and fallback fonts the patch uses, so the lookup is done before the row is drawn.

- [ ] The first frame showing an emoji or other fallback-font glyph does not pay the font lookup
- [ ] Before/after measurement recorded here

Related: obelus-oxj5.
