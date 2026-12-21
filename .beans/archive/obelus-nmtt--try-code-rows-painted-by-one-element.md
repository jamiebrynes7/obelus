---
# obelus-nmtt
title: Try code rows painted by one element
status: completed
type: task
priority: normal
created_at: 2026-12-16T22:35:48Z
updated_at: 2026-12-17T18:54:36Z
parent: obelus-zkkb
blocked_by:
    - obelus-1425
    - obelus-3r5p
---

**Spec:** `docs/specs/2026-12-16-own-the-diff.md` — Code rows painted by one element

## What to build

A prototype on a branch: a release build where the user can switch between the old and new code rows while scrolling a large review, and decide whether to keep the new ones.

## Acceptance criteria

- [x] A release build switches between old and new rows while running, in unified and split view
- [x] Benchmark numbers for both are recorded here
- [x] Recorded here, with evidence: whether such a row can give VoiceOver today's per-line label
- [x] Recorded here, with evidence: whether the hover comment button, line-number drags, line clicks and text selection work from the row's own geometry
- [x] The user's decision to keep or drop it is recorded here

## Constraints

- Nothing from the prototype lands on `main`.

## Notes

The user judges by feel; the numbers are background, not a pass mark. Profile behind this work (running app, build of 031841e): the main thread was busy 58% of a 10-second scroll, about 36% of that on per-row elements, layout and accessibility, 26% painting, 24% text shaping, 8% waiting for a drawable. Shaping cost remains with the new rows.

## Findings

**Try it:** `scripts/compare-code-rows.sh [base]` builds a release app, files this repo's own diff against `base` (default `main~40`) with a throwaway daemon and home, and opens it. "Old rows / New rows" in the header, or cmd-shift-d, switches.

**Benchmark** (M3 Pro, headless, no GPU work or accessibility tree; median of round 2, old to new):

| View | Scroll | Generated patch | Real patch (`main~40`, crates) |
|---|---|---|---|
| unified | 20px a frame | 0.89 to 0.35ms | 0.80 to 0.26ms |
| unified | 300px a frame | 2.6 to 0.47ms | 1.69 to 0.29ms |
| split | 20px a frame | 1.29 to 0.52ms | 1.04 to 0.32ms |
| split | 300px a frame | 3.39 to 0.66ms | 2.07 to 0.31ms |

The real-patch worst frame stayed at or below 1.05ms with new rows; old rows reached 38ms.

**VoiceOver: yes, in the accessibility tree.** Each row gives its line text, "Modified line 2, added" and a "Select Modified line 2" button. `voiceover_reads_each_line_with_its_side_and_change` checks both drawings. Not tried with VoiceOver itself.

**Input from the row's own geometry: yes.** `row_drawing_tests.rs` runs the same gestures at the same positions on both drawings: hover and comment button, line-number click and drag, text drag, double and triple click. Selections match. One difference: during a press the old rows report that no line is hovered; the new rows keep the hovered line.

**Looks:** of 84 UI scenarios, 62 were pixel-identical. 21 differ in a one-pixel-wide highlight edge; one differs in the scrollbar's fade.

**Gaps if kept:** highlight underline and strikethrough are not painted (obelus uses neither today); a very long line is assembled whole; `UI scenarios` that click a row by element id need another way to find it.

## Where this stands

2026-12-16: the user tried the demo, including with every CPU core busy, and found the new rows "definitely less affected by the background load". They have not yet said whether to keep them; that is the next step, then obelus-idkd.

## Decision

2026-12-17: the user decided to **keep** the new rows. obelus-idkd lands them.

## Summary of Changes

Added code rows painted by one element beside the old ones, a running switch, tests that run the same gestures on both, a benchmark of both and a demo script.
