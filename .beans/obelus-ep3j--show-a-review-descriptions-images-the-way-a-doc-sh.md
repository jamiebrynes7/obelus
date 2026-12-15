---
# obelus-ep3j
title: Show a review description's images the way a doc shows unattached images
status: todo
type: task
created_at: 2026-12-15T18:00:08Z
updated_at: 2026-12-15T18:00:08Z
---

Spawned by obelus-bfxs (ontological review, pre-existing). An image in a doc block with no attachment is shown as alt text (content/doc_image.rs, `with_images_as_alt_text`), but a review description hands its raw markdown to TextView (ui/review_description.rs), so the same image source behaves differently in the two places.

- [ ] Decide how a review description shows an image it has no attachment for
- [ ] A test pins it
