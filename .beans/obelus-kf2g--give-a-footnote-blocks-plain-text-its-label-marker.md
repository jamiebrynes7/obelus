---
# obelus-kf2g
title: 'Give a footnote block''s plain text its [^label]: marker'
status: completed
type: task
priority: normal
created_at: 2026-12-05T01:01:35Z
updated_at: 2026-12-05T11:56:29Z
---

Spawned by obelus-vk56 (ontological review).

A footnote definition's rendered markdown now starts with an italic [^label]: marker written by obelus, but Block::text for a FootnoteDefinition (plain_text in crates/obelus-app/src/content/markdown.rs) is just its children joined, with no marker. text is the block's aria label, so a footnote's accessible label does not say which footnote it is, against the fd8ad91 rule that plain text keeps the marker that is drawn.

## Acceptance criteria
- [x] A footnote block's text starts with [^label]: (sharing written_label with references), or the marker is decided to be decoration conveyed only by the DocFootnote role and the rule is narrowed to references

## Summary of Changes

plain_text now gives a FootnoteDefinition block the text [^label]: followed by its children's plain text. The label comes from written_label, the same call the drawn marker and footnote references use. An empty footnote's text is just [^label]:. So a footnote's aria label now names its footnote, as the fd8ad91 rule requires. The marker's punctuation is still written separately in the plain-text and drawn forms. The ontological review recommended accepting that, since the drawn form adds markdown escaping and italics.
