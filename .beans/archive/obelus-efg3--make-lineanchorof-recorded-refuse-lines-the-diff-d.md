---
# obelus-efg3
title: Make LineAnchor::of_recorded refuse lines the diff does not carry
status: completed
type: task
priority: normal
created_at: 2026-12-03T12:17:56Z
updated_at: 2026-12-13T16:48:12Z
---

Spawned by obelus-azsp. Related: obelus-c52b.

`LineAnchor::of_recorded` matches only path and side, so it returns an anchor for lines outside every hunk. obelus-azsp keeps those comments visible by filtering at the one call site in `recorded_diff` with `ReviewDiff::carries_every_line_of`. A future caller of `of_recorded` that skips the filter would bring the vanishing-comment bug back.

## Todo

- [x] Have `of_recorded` take the line-carrying check (e.g. a `has_line` predicate or the `DiffState`) and return None for lines the diff does not carry
- [x] Drop the call-site filter in `recorded_diff`
- [x] Fold this into obelus-c52b's single anchorability predicate if that lands first

## Summary of Changes

`LineAnchor::of` and `LineAnchor::of_recorded` take a `has_line` predicate and refuse, in their shared constructor `LineAnchor::on`, any anchor with a line the diff does not carry. Callers pass `DiffState::has_line`. `ReviewDiff::carries_every_line_of` and the call-site filters in `anchor_of` and `recorded_diff` are gone, so no caller can skip the check. `anchor_of` stays the single anchorability predicate from obelus-c52b. A predicate was chosen over `&DiffState` because building one needs a gpui Context, and over deriving it from `DiffFile` because gpui-component keeps `DiffFile::line_index` crate-private. Follow-up: obelus-lpt7.
