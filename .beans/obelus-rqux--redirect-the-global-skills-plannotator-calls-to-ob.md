---
# obelus-rqux
title: Redirect the global skills' plannotator calls to obelus in this repo
status: completed
type: task
priority: normal
created_at: 2026-12-09T15:31:18Z
updated_at: 2026-12-09T16:12:14Z
parent: obelus-fww2
blocked_by:
    - obelus-z2x1
---

**Spec:** `docs/specs/2026-12-09-daily-driving.md` — Components › redirecting the global skills

## What to build

In this repo, global skills that run plannotator (`brainstorming`, `writing-plans`, `plannotator:user-code-review`) file their reviews through obelus. The project `CLAUDE.md` says every user review here goes through `requesting-user-review` and maps plannotator's commands and decisions onto obelus (`annotate <file>` → a document, `review` → a code review, `annotated` → `changes_requested`). A checked-in project settings file adds a `PreToolUse` hook on Bash that denies any command invoking `plannotator`, with a reason naming `requesting-user-review` and the mapping.

## Acceptance criteria

- [x] Running `brainstorming` in this repo files its spec review in Obelus.app and routes on the decision
- [x] A `PreToolUse` payload for a `plannotator annotate` command piped into the hook yields a deny with the redirect reason
- [x] A payload for an unrelated command (e.g. `cargo test`) is allowed
- [x] The repo validation (including the `ast-grep` scan) still passes

## Constraints

- Outside this repo the global skills behave as before

## Summary of Changes

- `CLAUDE.md` routes every user review in this repo through `requesting-user-review`, mapping any skill's plannotator calls onto obelus. `requesting-user-review` owns the `changes_requested` loop; the calling skill routes only the final `approved` or `dismissed` (spec line updated to match).
- `.claude/settings.json` adds a `PreToolUse` hook on Bash, `.claude/hooks/deny-plannotator.jq`, denying commands that run plannotator at a shell command position (quoted strings and heredoc bodies are stripped first, so mentions pass) with a redirect reason.
- New `deny-plannotator` flake check pipes 28 deny/allow payloads through the hook as `settings.json` wires it.
- Exercised live: a `brainstorming` run's `plannotator annotate` was denied, re-filed through obelus, went through a Request changes round and was approved (throwaway spec, discarded).
