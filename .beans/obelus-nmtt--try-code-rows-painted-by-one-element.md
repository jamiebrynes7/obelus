---
# obelus-nmtt
title: Try code rows painted by one element
status: todo
type: task
priority: normal
created_at: 2026-12-16T22:35:48Z
updated_at: 2026-12-16T22:35:48Z
parent: obelus-zkkb
blocked_by:
    - obelus-1425
    - obelus-3r5p
---

**Spec:** `docs/specs/2026-12-16-own-the-diff.md` — Code rows painted by one element

## What to build

A prototype on a branch: a release build where the user can switch between the old and new code rows while scrolling a large review, and decide whether to keep the new ones.

## Acceptance criteria

- [ ] A release build switches between old and new rows while running, in unified and split view
- [ ] Benchmark numbers for both are recorded here
- [ ] Recorded here, with evidence: whether such a row can give VoiceOver today's per-line label
- [ ] Recorded here, with evidence: whether the hover comment button, line-number drags, line clicks and text selection work from the row's own geometry
- [ ] The user's decision to keep or drop it is recorded here

## Constraints

- Nothing from the prototype lands on `main`.

## Notes

The user judges by feel; the numbers are background, not a pass mark. Profile behind this work (running app, build of 031841e): the main thread was busy 58% of a 10-second scroll, about 36% of that on per-row elements, layout and accessibility, 26% painting, 24% text shaping, 8% waiting for a drawable. Shaping cost remains with the new rows.
