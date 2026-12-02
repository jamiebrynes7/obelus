---
# obelus-eh4a
title: Lay out branching and merging Mermaid flowcharts like Pele
status: todo
type: task
priority: normal
created_at: 2026-12-02T19:50:09Z
updated_at: 2026-12-02T19:50:09Z
parent: obelus-qf2w
blocked_by:
    - obelus-3ms8
---

**Spec:** `docs/specs/2026-12-02-mermaid-flowcharts.md` — Port, don't embed

## What to build

Arbitrary node-and-edge flowcharts (fan-out, fan-in, cycles, edges spanning several ranks) get Pele's full layered layout: ranking, crossing reduction, node positioning and edge routing.

## Acceptance criteria

- [ ] Corpus cases whose only features are plain nodes and plain arrows, in any graph shape, are off the "expected to differ" list and match Pele.
- [ ] The UI scenario includes a branching flowchart with a cycle.
