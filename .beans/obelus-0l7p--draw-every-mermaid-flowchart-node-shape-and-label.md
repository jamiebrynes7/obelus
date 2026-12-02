---
# obelus-0l7p
title: Draw every Mermaid flowchart node shape and label form
status: todo
type: task
priority: normal
created_at: 2026-12-02T19:50:09Z
updated_at: 2026-12-02T19:50:09Z
parent: obelus-qf2w
blocked_by:
    - obelus-eh4a
---

**Spec:** `docs/specs/2026-12-02-mermaid-flowcharts.md` — Port, don't embed; Out of scope

## What to build

Every flowchart node shape, in both the bracket syntax and the `@{ shape: … }` syntax, and every label form: multi-line, markdown strings, entity-escaped text, and wrapped labels.

## Acceptance criteria

- [ ] Corpus cases whose only extra features are node shapes and label forms are off the "expected to differ" list and match Pele.
- [ ] A node that refers to an image or icon draws without it, and matches Pele with no icon resolver supplied.
