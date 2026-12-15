---
# obelus-24o1
title: Give a block or description whose markdown reads as nothing a non-empty accessible name
status: todo
type: task
created_at: 2026-12-15T18:00:08Z
updated_at: 2026-12-15T18:00:08Z
---

Spawned by obelus-bfxs (code review, pre-existing). Markdown made only of a link definition, an HTML comment or an image flattens to an empty `plain_text`, so a review description (`ReviewDescription.accessible_name`) or a doc `Block.accessible_name` gets an empty aria label while text is drawn, and VoiceOver announces nothing.

- [ ] Decide the fallback label
- [ ] Tests pin it for a block and a description
