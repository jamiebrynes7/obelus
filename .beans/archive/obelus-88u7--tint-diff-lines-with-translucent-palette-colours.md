---
# obelus-88u7
title: Tint diff lines with translucent palette colours
status: scrapped
type: task
priority: normal
created_at: 2026-12-11T16:27:34Z
updated_at: 2026-12-16T21:04:38Z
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

## Reasons for Scrapping

Already true, apart from the marker column. gpui-kit's diff tints added and removed rows, gutters included, with the theme's success and danger slots at 12%, and word-level changes at 30% on top. obelus-vfsy maps those slots from the palette's success and error roles, so the tints follow the palette in unified and split views, light and dark (checked on renders of both).

The `+`/`-` column stays out: obelus-pnta removed it so the start-comment `+` reads as the gutter, and the spec says changed lines are told apart by colour alone. The user confirmed both that and 12% for row and gutter alike, rather than 13% and 10%, which would need a gpui-kit change.
