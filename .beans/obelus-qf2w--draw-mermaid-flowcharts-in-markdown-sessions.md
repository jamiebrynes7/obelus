---
# obelus-qf2w
title: Draw Mermaid flowcharts in markdown sessions
status: todo
type: epic
priority: normal
created_at: 2026-12-02T19:49:47Z
updated_at: 2026-12-03T20:32:20Z
blocked_by:
    - obelus-255b
---

**Goal:** A ` ```obelus:mermaid ` flowchart in a markdown session draws as a themed diagram, from a hand port of Pele's flowchart renderer to Rust.

**Spec:** docs/specs/2026-12-02-mermaid-flowcharts.md

**Testing seam:** the parity test, which compares the `obelus-diagram` crate's SVG byte-for-byte with the pinned Pele release's `render()` over Pele's flowchart corpus, run under the flake checks; plus a UI scenario rendered with the producing-ui-evidence skill.

The tickets run one at a time in order: they all touch the same render code.
