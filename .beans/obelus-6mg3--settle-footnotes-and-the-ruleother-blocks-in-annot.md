---
# obelus-6mg3
title: Settle footnotes and the Rule/Other blocks in annotate docs
status: todo
type: task
priority: normal
created_at: 2026-11-30T19:59:03Z
updated_at: 2026-11-30T20:00:01Z
blocking:
    - obelus-07ln
---

Spawned by obelus-hysz. Should be settled before or within obelus-07ln.

`MarkdownDoc` (crates/obelus-app/src/content/markdown.rs) renders each block separately, with only the link reference definitions that block uses in scope. GFM footnotes are not handled:
- a paragraph's `[^1]` renders without its definition
- the footnote definition becomes its own `BlockKind::Other` block

The spec's anchorable kinds (paragraph, list item, heading, code block, table, quote) also leave out `BlockKind::Rule` and `BlockKind::Other`. Decide whether those can carry comments.

A link definition nested in a container (e.g. a blockquote) is appended to the blocks that reference it using its own span, which drops the container's `>` prefix. That works for single-line definitions only.

## Acceptance criteria
- [ ] Footnote references render with their definitions, or the limitation is decided and pinned by a test
- [ ] Whether Rule and Other blocks are anchorable is decided and recorded in the spec
