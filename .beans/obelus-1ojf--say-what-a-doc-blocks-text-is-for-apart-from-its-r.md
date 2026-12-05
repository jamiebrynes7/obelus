---
# obelus-1ojf
title: Say what a doc block's text is for, apart from its rendered text
status: todo
type: task
created_at: 2026-12-05T13:34:11Z
updated_at: 2026-12-05T13:34:11Z
---

Spawned by obelus-rmfc (ontological review). A markdown block now has two texts: `Block.text` (content/markdown.rs, built by `plain_text`, used for the block's accessible label and anchor quoting) and the TextView's rendered text, which find searches and highlights (TextViewState::rendered_text). They can disagree, e.g. footnote references and list-item joins, so a block's label does not say what find will match.

Rename `Block.text` for its role (label / quote text), or derive it from the rendered text, so 'text' means one thing.

- [ ] Decide which text is the block's text, and name the other for its use
- [ ] Tests still pin labels, quotes and find
