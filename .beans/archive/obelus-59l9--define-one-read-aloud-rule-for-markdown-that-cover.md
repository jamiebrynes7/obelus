---
# obelus-59l9
title: Define one read-aloud rule for markdown that covers images and raw HTML
status: completed
type: task
priority: normal
created_at: 2026-12-15T18:00:08Z
updated_at: 2026-12-16T15:19:13Z
---

Spawned by obelus-bfxs (ontological review, Entrenched). Doc blocks and review descriptions are drawn by gpui-kit's TextView markdown parser but named through the markdown crate's mdast `plain_text` (content/markdown.rs). Where they disagree: an image contributes nothing to an accessible name (mdast ToString treats Image/ImageReference as void) while TextView draws something, and an `Html` node is read aloud as its raw markup.

- [x] Decide what an image and raw HTML read as in an accessible name
- [x] Apply it in `plain_text` so doc blocks, table cells and review descriptions all follow it
- [x] Tests pin the image and HTML cases

## Summary of Changes

One read-aloud rule now lives in `plain_text` (content/markdown.rs), which gives doc blocks, list items, table cells and review descriptions their accessible names:

- An image reads as its alt text, which is what a doc block draws in its place (`with_images_as_alt_text`). The 🖼 mark drawn before an attached in-text image is visual only, and a test pins that. The arm reuses `doc_image::alt_of`, so an image's alt is defined in one place.
- Raw HTML reads as its text with tags and comments removed and whitespace collapsed. This is done by the new `content::raw_html::text_of_raw_html`. The stripper keeps a quoted `>` inside the tag, skips `<style>`/`<script>` bodies (TextView never draws them), and handles abruptly closed comments.

At review the user chose to keep the HTML rule approximate rather than take html5ever on as a direct dependency. That makes `plain_text` a hand-kept mirror of what TextView draws. The remaining gaps (entities, block adjacency, `<br>`, `<img alt>`) are tracked in obelus-3fr7. obelus-24o1 still names an image among inputs that flatten to an empty name; that now holds only for an image with empty alt.

Follow-ups: obelus-3fr7, obelus-ialy
