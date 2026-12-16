---
# obelus-ialy
title: Draw a raw HTML <img> by the same rule as a markdown image
status: todo
type: bug
priority: low
created_at: 2026-12-16T15:19:06Z
updated_at: 2026-12-16T15:19:06Z
---

Found during obelus-59l9 (ontological review, pre-existing). `with_images_as_alt_text` (crates/obelus-app/src/content/doc_image.rs) collects only mdast image nodes. So TextView draws a raw HTML `<img>` in a doc block as a real image (gpui-base html.rs), while a markdown image whose destination is remote or unattached is drawn as its alt text. That makes two drawing rules for one kind of thing.

- [ ] Decide how a raw HTML <img> in a doc block is drawn
- [ ] A test pins it
