---
# obelus-88u7
title: Tint diff lines with translucent palette colours
status: todo
type: task
created_at: 2026-12-11T16:27:34Z
updated_at: 2026-12-11T16:27:34Z
parent: obelus-g0or
blocked_by:
    - obelus-vfsy
---

## What to build

Added and removed diff lines are tinted with the palette's success and error roles at low opacity (around 13% on the row, 10% in the line-number gutter) rather than solid fills, in unified and split views. A narrow `+`/`-` column marks each changed line. Word-level highlights stay distinguishable on top of the row tint.

## Acceptance criteria

- [ ] Added and removed rows and their gutters are tinted from the palette's success and error roles at partial opacity, in unified and split diffs.
- [ ] Changed lines show a `+` or `-` marker column.
- [ ] Word-level change highlights remain visible against the row tint in light and dark.
- [ ] Before/after renders of a review diff (unified and split) in light and dark.
