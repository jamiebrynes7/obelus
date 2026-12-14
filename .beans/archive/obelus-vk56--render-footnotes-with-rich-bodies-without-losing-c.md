---
# obelus-vk56
title: Render footnotes with rich bodies without losing content
status: completed
type: task
priority: normal
created_at: 2026-12-04T21:47:10Z
updated_at: 2026-12-05T01:05:32Z
---

Spawned by obelus-6mg3.

A footnote definition is its own block (BlockKind::Footnote) and can carry comments. gpui-base renders a FootnoteDefinition by flattening its children into a single paragraph through parse_inline_children (gpui-base 0.12, text/format/markdown.rs, the FootnoteDefinition arm):
- separate paragraphs inside a footnote run together with no break
- code blocks and lists inside a footnote are dropped as unsupported inline nodes

A reviewer can comment on a footnote whose visible text is missing content that is in its source.

## Acceptance criteria
- [x] A footnote with several paragraphs, a list and a code block shows all of its content, or the limitation is decided and pinned by a test

## Summary of Changes

A footnote block's rendered markdown is no longer the raw definition (which gpui-base flattens into one paragraph). obelus now hands gpui an escaped italic [^label]: marker followed by the footnote's body, sliced from source with its continuation indent removed by column (tabs to 4-column stops, overshoot kept as spaces). Lazy continuation lines starting with punctuation are escaped so they cannot become a setext underline or table outside the footnote; CRLF and lone CR endings are normalised. A table-driven test re-parses the rendered markdown and checks it yields the same blocks as the footnote's children. The written label is shared with footnote references through written_label, the spec states how a definition renders, and a ui scenario (open-footnoted-session) shows a rich footnote.

Follow-up: obelus-kf2g (a footnote block's plain text lacks its marker).
