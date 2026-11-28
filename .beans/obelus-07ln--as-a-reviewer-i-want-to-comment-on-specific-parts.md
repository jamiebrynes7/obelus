---
# obelus-07ln
title: As a reviewer, I want to comment on specific parts of a doc
status: todo
type: feature
priority: normal
created_at: 2026-11-28T16:51:57Z
updated_at: 2026-11-28T16:51:58Z
parent: obelus-255b
blocked_by:
    - obelus-hysz
    - obelus-k8lt
---

**Spec:** `docs/specs/2026-11-28-obelus.md` — Session model (decision annotations), GUI: Obelus.app (annotate anchoring)

## What to build

Clicking a rendered block attaches an inline comment beneath it. Comments are editable and deletable until the decision is submitted.

## Acceptance criteria

- [ ] Each annotation in the decision carries the original file path, the block's source line range and its verbatim quote
- [ ] Edited and deleted comments are reflected in the submitted decision
- [ ] Verified by committed tests that `nix flake check` runs: unit tests of block → source-range mapping over a fixture doc, and a gpui test that adds, edits and deletes comments then asserts the decision JSON
