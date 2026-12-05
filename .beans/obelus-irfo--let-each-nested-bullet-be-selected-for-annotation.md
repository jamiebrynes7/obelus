---
# obelus-irfo
title: Let each nested bullet be selected for annotation on its own
status: completed
type: task
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T17:16:19Z
parent: obelus-302v
---

In a nested bullet list, each nested item should be selectable for annotation independently of its parent item and siblings.

## Summary of Changes

Every list item, at any nesting, is its own block, indented by its nesting. An item with a nested list covers only its own text; what follows a nested list inside an item is a block at the nested nesting. Nested blocks render dedented so later lines keep their meaning out of context.
