---
# obelus-rqux
title: Redirect the global skills' plannotator calls to obelus in this repo
status: todo
type: task
priority: normal
created_at: 2026-12-09T15:31:18Z
updated_at: 2026-12-09T15:31:18Z
parent: obelus-fww2
blocked_by:
    - obelus-z2x1
---

**Spec:** `docs/specs/2026-12-09-daily-driving.md` — Components › redirecting the global skills

## What to build

In this repo, global skills that run plannotator (`brainstorming`, `writing-plans`, `plannotator:user-code-review`) file their reviews through obelus. The project `CLAUDE.md` says every user review here goes through `requesting-user-review` and maps plannotator's commands and decisions onto obelus (`annotate <file>` → a document, `review` → a code review, `annotated` → `changes_requested`). A checked-in project settings file adds a `PreToolUse` hook on Bash that denies any command invoking `plannotator`, with a reason naming `requesting-user-review` and the mapping.

## Acceptance criteria

- [ ] Running `brainstorming` in this repo files its spec review in Obelus.app and routes on the decision
- [ ] A `PreToolUse` payload for a `plannotator annotate` command piped into the hook yields a deny with the redirect reason
- [ ] A payload for an unrelated command (e.g. `cargo test`) is allowed
- [ ] The repo validation (including the `ast-grep` scan) still passes

## Constraints

- Outside this repo the global skills behave as before
