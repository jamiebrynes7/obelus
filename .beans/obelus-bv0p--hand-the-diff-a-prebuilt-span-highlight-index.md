---
# obelus-bv0p
title: Hand the diff a prebuilt span-highlight index
status: todo
type: task
priority: normal
created_at: 2026-12-15T16:12:20Z
updated_at: 2026-12-22T19:01:49Z
blocked_by:
    - obelus-1425
---

Spawned by obelus-e4w9.

ReviewDiff now caches its find highlights with the matches, but gpui-kit 0.12's Diff::span_highlights still builds a HashMap<DiffLinePosition, Vec<DiffSpanHighlight>> from them on every render, cloning each path twice. On a large diff with many matches that per-frame O(n) index build remains.

Needs gpui-kit to accept a prebuilt or shared (Rc) highlight index, so obelus can build it once per find/step/theme change.

- [ ] A diff render does not re-index the find highlights

## Now done in obelus-diff

obelus is taking its own copy of the Diff component (docs/specs/2026-12-16-own-the-diff.md), so this change is made there, not upstream. This replaces any step here about waiting for, bumping or raising it in gpui-kit.

`obelus-diff` can accept a prebuilt highlight index, so this no longer waits on gpui-kit.

## Measured (2026-12-22)

Headless diff scroll, 109KB patch: rebuilding the find-highlight index costs +0.13ms a frame at 1,000 matches and +0.31ms at 3,000, all in request_layout, only while find is active.
