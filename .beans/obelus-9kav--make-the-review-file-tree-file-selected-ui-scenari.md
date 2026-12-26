---
# obelus-9kav
title: Make the review-file-tree-file-selected UI scenario render deterministically
status: todo
type: bug
priority: low
created_at: 2026-12-26T19:26:25Z
updated_at: 2026-12-26T19:26:25Z
---

Found while checking obelus-vq8q's renders. Rendering review-file-tree-file-selected three times on the same code gives three different PNGs; the difference is a strip at the diff's right edge (x≈2538–2549, y≈803–1589 at scale 2), where the overlay scrollbar fades after the scenario scrolls to the selected file. A nondeterministic scenario can hide a real regression in before/after comparisons.

## Todo

- [ ] Find what varies between runs (scrollbar fade timing, most likely)
- [ ] Make the scenario wait for a settled state, or hold the scrollbar steady, so repeated renders are byte-identical
