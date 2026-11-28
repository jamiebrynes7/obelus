---
# obelus-0axh
title: As a reviewer, I want to read a filed diff
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-28T16:51:58Z
parent: obelus-255b
blocked_by:
    - obelus-eifj
    - obelus-pr7y
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — GUI: Obelus.app (review content pane), Error handling (unparseable patch)

## What to build

Selecting a review session shows a file-by-file unified diff with collapsible files and syntax highlighting.

## Acceptance criteria

- [ ] Files in a fixture patch render separately and collapse/expand
- [ ] A patch that doesn't parse shows as raw text with a banner, and the session can still be decided
- [ ] Verified by committed tests that `nix flake check` runs: patch-parser unit tests (including malformed input) and a gpui test over fixture patches
