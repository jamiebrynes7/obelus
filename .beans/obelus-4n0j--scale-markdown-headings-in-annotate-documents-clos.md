---
# obelus-4n0j
title: Scale markdown headings in annotate documents closer to body text
status: todo
type: task
priority: low
created_at: 2026-12-03T22:02:57Z
updated_at: 2026-12-03T22:02:57Z
---

Spawned by obelus-0d70 (user acceptance feedback).

During the acceptance pass for review descriptions, the user noted that markdown headings render too large, and that this may be a general concern. The review description panel (crates/obelus-app/src/ui/review_description.rs) now scales them with a TextViewStyle heading_font_size resolver (h1 1.25x, h2 1.125x, h3 and smaller 1x of the base size). The annotate view (crates/obelus-app/src/ui/markdown.rs) still uses TextView's default heading scale (h1 2rem, h2 1.5rem, ...).

- [ ] Decide with the user on a heading scale for annotate documents
- [ ] Apply it in markdown.rs, sharing the resolver with review_description.rs if the scales match
- [ ] Re-render the annotate UI scenarios as evidence
