---
# obelus-n6j9
title: Draw a lightbox image before the first click
status: todo
type: bug
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-09T16:01:54Z
parent: obelus-fww2
---

From dogfooding: opening an image in the lightbox shows nothing until the reviewer clicks inside it; then the image appears. Likely the lightbox (crates/obelus-app/src/ui/lightbox.rs, drawn_image.rs) does not re-render once the image finishes loading/decoding, and the click's cx.notify is what repaints. Reproduce it, make the image draw as soon as it is ready, and cover it with a test or UI scenario.
