---
# obelus-1ojf
title: Say what a doc block's text is for, apart from its rendered text
status: completed
type: task
priority: normal
created_at: 2026-12-05T13:34:11Z
updated_at: 2026-12-05T13:50:06Z
---

Spawned by obelus-rmfc (ontological review). A markdown block now has two texts: `Block.text` (content/markdown.rs, built by `plain_text`, used for the block's accessible label and anchor quoting) and the TextView's rendered text, which find searches and highlights (TextViewState::rendered_text). They can disagree, e.g. footnote references and list-item joins, so a block's label does not say what find will match.

Rename `Block.text` for its role (label / quote text), or derive it from the rendered text, so 'text' means one thing.

- [x] Decide which text is the block's text, and name the other for its use
- [x] Tests still pin labels, quotes and find

## Summary of Changes

The rendered text stays the block's text: it is what the TextView draws and what find searches. `Block.text` is renamed `Block.accessible_name`, reusing the word `FileChange::accessible_name` already uses for what goes to `aria_label`. Its only consumer is the block's aria label. Anchor quotes never used it; they quote `Block.source`. The flattening helpers keep their `plain_text` names, because that is what they compute.

Deriving the name from `TextViewState::rendered_text` was rejected. That text exists only after the async parse lands, and it is newline-joined.

A new integration test (`each_block_is_labelled_with_its_accessible_name`) pins that each block element carries its accessible name, including where it differs from the painted text (footnote reference, nested list). The mermaid spec now says "accessible name" instead of "plain text".
