---
# obelus-n6j9
title: Draw a lightbox image before the first click
status: completed
type: bug
priority: normal
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-09T17:19:36Z
parent: obelus-fww2
---

From dogfooding: opening an image in the lightbox shows nothing until the reviewer clicks inside it; then the image appears. Likely the lightbox (crates/obelus-app/src/ui/lightbox.rs, drawn_image.rs) does not re-render once the image finishes loading/decoding, and the click's cx.notify is what repaints. Reproduce it, make the image draw as soon as it is ready, and cover it with a test or UI scenario.

## Summary of Changes

The lightbox's measuring canvases (stage bounds, region card heights) called window.refresh() in prepaint. gpui drops a refresh while it is drawing, so the frame that first measured the stage never got a follow-up. The image, which is placed from the stage bounds, did not appear until the next input. Both canvases now call redraw_after_this_draw. That is doc_rows' existing on_next_frame redraw helper, moved to ui/redraw.rs. A new ast-grep rule, no-refresh-while-drawing, bans window.refresh() inside canvas(...). Two integration tests dispatch a raw click and draw only the frames the window asks for: one checks that the image is drawn, the other that a region card is placed by its measured height. Both fail without the fix.
