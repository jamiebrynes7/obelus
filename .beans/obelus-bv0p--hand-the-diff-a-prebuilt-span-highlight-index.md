---
# obelus-bv0p
title: Hand the diff a prebuilt span-highlight index
status: todo
type: task
created_at: 2026-12-15T16:12:20Z
updated_at: 2026-12-15T16:12:20Z
---

Spawned by obelus-e4w9.

ReviewDiff now caches its find highlights with the matches, but gpui-kit 0.12's Diff::span_highlights still builds a HashMap<DiffLinePosition, Vec<DiffSpanHighlight>> from them on every render, cloning each path twice. On a large diff with many matches that per-frame O(n) index build remains.

Needs gpui-kit to accept a prebuilt or shared (Rc) highlight index, so obelus can build it once per find/step/theme change.

- [ ] A diff render does not re-index the find highlights
