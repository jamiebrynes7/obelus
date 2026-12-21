---
# obelus-idkd
title: Draw code rows with one element
status: completed
type: task
priority: normal
created_at: 2026-12-16T22:35:48Z
updated_at: 2026-12-17T20:22:32Z
parent: obelus-zkkb
blocked_by:
    - obelus-nmtt
---

**Spec:** `docs/specs/2026-12-16-own-the-diff.md` — Code rows painted by one element

Scrap this if the user drops the prototype.

## What to build

The new code rows on `main`, replacing the old ones.

## Acceptance criteria

- [x] Code rows in unified and split view are painted by one element each, and the old rows and the switch are gone
- [x] Mouse, keyboard and VoiceOver behaviour match the old rows, covered by tests
- [x] The UI scenarios match the old rows, accepted by the user
- [x] Benchmark numbers against the baseline are recorded here

## Notes

Split this ticket if the prototype shows it is too big for one change.

## Benchmark

M3 Pro, headless, median of round 2 over the crates diff `main~40` to d257977. The baseline is the old rows on the same patch.

| View | Scroll | Old rows | Landed rows |
|---|---|---|---|
| unified | 20px a frame | 0.80ms | 0.31ms |
| unified | 300px a frame | 1.69ms | 0.36ms |
| split | 20px a frame | 1.04ms | 0.36ms |
| split | 300px a frame | 2.07ms | 0.37ms |

With a 234KB line on screen (p95, unified, 20px a frame): 5.8ms before, 39ms in the prototype, 3.3ms now that lines assembled for the previous frame are kept.

The app's own tests pass with one helper changed (it now checks that a comment sits beneath its line), and the UI scenarios are unchanged: in test builds a row marks where it painted its line numbers and code, under the ids the old elements had.

## Looks

Acceptance approved 2026-12-17. After the review fixes, 83 of 84 scenarios are pixel-identical to the old rows in light and in dark; the last differs by 1/255 in the scrollbar's fade.

## Choices to confirm in review

- `DiffHoverHighlight::Line` and `Both` are dropped: obelus uses only `LineNumber`, and they were not in obelus-1425's list.
- Fixed along the way: in a unified diff, a drag after a triple click could anchor to the removed line above. The old rows had this too.
- VoiceOver itself has not been tried; tests check the tree, roles, wording and positions.

## Selecting on a long line

One redraw with a selection on a 40KB line: 4.8ms with the old rows, 0.74ms now (4ms at 234KB). An earlier version of this change took 326ms; only chunks of at most 512 bytes that are in view are laid out for selection.

## Summary of Changes

Every code row in the diff, unified and split, is now one element that paints its own text, highlights, line numbers and selection. Word pieces are shaped once and lines assembled for the previous frame are kept, so scrolling costs about 0.3 to 0.4ms a frame. The old rows, the switch between the two and the comparison script are gone. Hit testing, selection, hover and the accessibility tree work from where each line was painted.
