---
# obelus-yl49
title: Apply Mermaid flowchart styling and configuration
status: todo
type: task
priority: normal
created_at: 2026-12-02T19:50:10Z
updated_at: 2026-12-02T19:50:10Z
parent: obelus-qf2w
blocked_by:
    - obelus-nzr6
---

**Spec:** `docs/specs/2026-12-02-mermaid-flowcharts.md` — Success criteria

## What to build

Per-diagram styling and configuration: `classDef`, `class`, `:::`, `style`, `linkStyle`, front-matter configuration, and titles. This finishes the flowchart port.

## Acceptance criteria

- [ ] Every flowchart corpus case matches Pele, and the "expected to differ" list no longer exists.
- [ ] A style that sets a colour explicitly keeps that colour after theming; everything else takes theme colours.
- [ ] Clickable links and `click` callbacks in a flowchart do not make it fail to draw.
