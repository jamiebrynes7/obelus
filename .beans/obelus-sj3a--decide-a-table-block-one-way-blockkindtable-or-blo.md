---
# obelus-sj3a
title: 'Decide a table block one way: BlockKind::Table or block.table'
status: todo
type: task
created_at: 2026-12-18T11:27:02Z
updated_at: 2026-12-18T11:27:02Z
---

Found by the ontological review of obelus-gldd. Whether a markdown block is a table is asked two ways: `block.kind == BlockKind::Table` (ui/markdown.rs `role`, content/markdown.rs tests) and `block.table.is_some()` (ui/markdown.rs block rendering, excerpt.rs). They agree for markdown tables only because `Table::of` and `BlockKind::of` both key off `Node::Table`; obelus-gldd's front matter is the first block where they differ (a `BlockKind::FrontMatter` with a table). Pick one authority and have every caller ask it.

## Todo

- [ ] Choose the authority for "this block is drawn as a table"
- [ ] Route role, rendering and excerpt through it
