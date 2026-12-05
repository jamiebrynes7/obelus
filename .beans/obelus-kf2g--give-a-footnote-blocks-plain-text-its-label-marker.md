---
# obelus-kf2g
title: 'Give a footnote block''s plain text its [^label]: marker'
status: todo
type: task
created_at: 2026-12-05T01:01:35Z
updated_at: 2026-12-05T01:01:35Z
---

Spawned by obelus-vk56 (ontological review).

A footnote definition's rendered markdown now starts with an italic [^label]: marker written by obelus, but Block::text for a FootnoteDefinition (plain_text in crates/obelus-app/src/content/markdown.rs) is just its children joined, with no marker. text is the block's aria label, so a footnote's accessible label does not say which footnote it is, against the fd8ad91 rule that plain text keeps the marker that is drawn.

## Acceptance criteria
- [ ] A footnote block's text starts with [^label]: (sharing written_label with references), or the marker is decided to be decoration conveyed only by the DocFootnote role and the rule is narrowed to references
