---
# obelus-hysz
title: As a reviewer, I want to read a filed markdown doc
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-28T16:51:58Z
parent: obelus-255b
blocked_by:
    - obelus-pr7y
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (annotate content pane)

## What to build

Selecting an annotate session renders its markdown in the content pane.

## Acceptance criteria

- [ ] Headings, paragraphs, lists, code blocks, tables and block quotes in a fixture doc render as distinct blocks
- [ ] Verified by committed tests that `nix flake check` runs: a gpui test over a fixture doc
