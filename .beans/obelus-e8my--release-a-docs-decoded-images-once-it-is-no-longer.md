---
# obelus-e8my
title: Release a doc's decoded images once it is no longer shown
status: todo
type: bug
created_at: 2027-01-01T22:03:51Z
updated_at: 2027-01-01T22:03:51Z
---

gpui caches every decoded image until `remove_asset` is called, and obelus never calls it, so each distinct image in every doc viewed stays decoded until the app quits. Found while fixing obelus-vwy7 by reading the code; the size is not measured.

The images are drawn with `ImageSource::Image` in `drawn_image.rs` and `lightbox.rs`.

- [ ] Measure the growth from opening docs with large images
- [ ] Release the decoded images when another session is shown or the session closes. `remove_asset` only clears the asset cache; the sprite atlas needs `App::drop_image` too
- [ ] Cover it with a test (`Image::is_asset_cached` is available under test-support)

One option: decode in `ImageLoad::of` and draw with `ImageSource::Render`, so the doc owns the decoded image and bypasses the asset cache.
