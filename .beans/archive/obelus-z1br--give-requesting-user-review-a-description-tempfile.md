---
# obelus-z1br
title: Give requesting-user-review a description tempfile command that works under GNU mktemp
status: completed
type: bug
priority: normal
created_at: 2026-12-16T11:33:37Z
updated_at: 2026-12-16T11:33:50Z
---

Agents follow the skill's bare `mktemp` hint with `f=$(mktemp -t prefix).md`. The devShell's GNU coreutils mktemp rejects a template without XXX and prints nothing, so `f` becomes `.md`, the description lands in the worktree root, and `obelus review` files it as an untracked new file in the diff (seen in 8 stored sessions).

- [x] Spell out a portable command in the skill

## Summary of Changes

The skill now gives `f=$(mktemp -d)/description.md`, which works with both GNU and BSD mktemp. It says to pass `--description-file` in the same shell command, and warns off `mktemp -t <prefix>`.
