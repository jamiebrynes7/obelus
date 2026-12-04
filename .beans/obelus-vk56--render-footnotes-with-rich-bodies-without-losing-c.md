---
# obelus-vk56
title: Render footnotes with rich bodies without losing content
status: todo
type: task
created_at: 2026-12-04T21:47:10Z
updated_at: 2026-12-04T21:47:10Z
---

Spawned by obelus-6mg3.

A footnote definition is its own block (BlockKind::Footnote) and can carry comments. gpui-base renders a FootnoteDefinition by flattening its children into a single paragraph through parse_inline_children (gpui-base 0.12, text/format/markdown.rs, the FootnoteDefinition arm):
- separate paragraphs inside a footnote run together with no break
- code blocks and lists inside a footnote are dropped as unsupported inline nodes

A reviewer can comment on a footnote whose visible text is missing content that is in its source.

## Acceptance criteria
- [ ] A footnote with several paragraphs, a list and a code block shows all of its content, or the limitation is decided and pinned by a test
