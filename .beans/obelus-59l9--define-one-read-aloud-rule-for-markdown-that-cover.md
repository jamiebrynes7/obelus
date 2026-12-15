---
# obelus-59l9
title: Define one read-aloud rule for markdown that covers images and raw HTML
status: todo
type: task
created_at: 2026-12-15T18:00:08Z
updated_at: 2026-12-15T18:00:08Z
---

Spawned by obelus-bfxs (ontological review, Entrenched). Doc blocks and review descriptions are drawn by gpui-kit's TextView markdown parser but named through the markdown crate's mdast `plain_text` (content/markdown.rs). Where they disagree: an image contributes nothing to an accessible name (mdast ToString treats Image/ImageReference as void) while TextView draws something, and an `Html` node is read aloud as its raw markup.

- [ ] Decide what an image and raw HTML read as in an accessible name
- [ ] Apply it in `plain_text` so doc blocks, table cells and review descriptions all follow it
- [ ] Tests pin the image and HTML cases
