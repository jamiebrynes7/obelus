---
# obelus-6mg3
title: Settle footnotes and the Rule/Other blocks in annotate docs
status: completed
type: task
priority: normal
created_at: 2026-11-30T19:59:03Z
updated_at: 2026-12-04T21:48:10Z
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
- [x] Whether Rule and Other blocks are anchorable is decided and recorded in the spec

## Summary of Changes

Decisions (the user's): a footnote definition is its own block, and it can carry comments. Other blocks (raw HTML) can carry comments; Rule blocks cannot.

- content/markdown.rs: new `BlockKind::Footnote` for a GFM footnote definition (it used to be Other). A reference renders as written (`[^q]`), because each block is parsed on its own and markdown-rs resolves a reference only when its definition is in the same parse. `plain_text` keeps `[^q]`, so a block's text matches what is drawn. A test pins both. The free fn `anchorable` is now `block_nodes`: it picks the nodes that become blocks, not the ones that take comments.
- ui/markdown.rs: a footnote block gets `Role::DocFootnote`.
- Spec (Annotate): lists footnote and other blocks as anchorable, excludes horizontal rules, and states how footnotes render.

No anchorability predicate exists in code yet. A `BlockKind::is_anchorable` with no caller would fail `-D dead-code`. obelus-07ln should add it next to the click-to-comment affordance and gate on it, excluding `Rule`.

Not addressed: a link definition nested in a container (e.g. a blockquote) and spanning several lines still loses the container's `>` prefix when appended. Single-line definitions work.

Follow-ups: obelus-vk56 (footnotes with rich bodies render lossily).
