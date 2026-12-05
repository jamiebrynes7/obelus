---
# obelus-qq7c
title: Comment on a doc block from the keyboard
status: todo
type: task
priority: low
created_at: 2026-12-05T10:33:10Z
updated_at: 2026-12-05T10:33:10Z
parent: obelus-255b
---

Spawned by obelus-07ln. Block comments in an annotate doc are mouse-only: blocks carry document roles, are not focusable, and nothing opens a comment from the keyboard (the diff has the same gap, obelus-wu1g). Also, every doc comment's textarea is labelled "Comment", so a screen reader cannot tell several open ones apart; label each by its block (e.g. truncated block text).

- [ ] A focused block opens a comment from the keyboard
- [ ] Each doc comment's textarea is labelled by its block
