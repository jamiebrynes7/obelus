---
# obelus-3ms8
title: Draw a straight-line Mermaid flowchart in a markdown session
status: todo
type: task
priority: normal
created_at: 2026-12-02T19:50:09Z
updated_at: 2026-12-02T19:50:09Z
parent: obelus-qf2w
blocked_by:
    - obelus-ry7u
---

**Spec:** `docs/specs/2026-12-02-mermaid-flowcharts.md` — Same SVG as Pele, then themed; Markdown integration

## What to build

The end-to-end pipeline for the simplest flowchart: a chain of plain rectangular nodes joined by plain arrows, in any direction (TD, LR, BT, RL). The port draws it identically to Pele. In the app, a ` ```obelus:mermaid ` fence holding such a flowchart is a drawn-fence markdown block (a general block kind naming its display, per the spec's "Drawn fences") and shows as a diagram. The theming step fills in Pele's CSS custom properties from the active gpui theme, the diagram scales down to fit the pane, and switching themes re-themes it without re-running layout.

## Acceptance criteria

- [ ] Corpus cases that are straight-line flowcharts are off the "expected to differ" list and match Pele.
- [ ] A UI scenario shows a straight-line flowchart in a markdown session, in light and dark themes, using theme colours.
- [ ] A flowchart wider than the content pane scales down to fit it.
- [ ] A ` ```obelus:mermaid ` fence holding another diagram type, or a flowchart that fails to parse, still shows as a code block of its source.
- [ ] A plain ` ```mermaid ` fence stays a code block of its source.
- [ ] The themed SVG contains no `var(` references.
- [ ] A reviewer can annotate a diagram block, and the annotation anchors to the fence's source lines, as for a code block.

## Notes

The theming step only needs to handle the custom-property forms the port emits (the spec's "Same SVG as Pele, then themed").
