---
# obelus-efg3
title: Make LineAnchor::of_recorded refuse lines the diff does not carry
status: todo
type: task
created_at: 2026-12-03T12:17:56Z
updated_at: 2026-12-03T12:17:56Z
---

Spawned by obelus-azsp. Related: obelus-c52b.

`LineAnchor::of_recorded` matches only path and side, so it returns an anchor for lines outside every hunk. obelus-azsp keeps those comments visible by filtering at the one call site in `recorded_diff` with `ReviewDiff::carries_every_line_of`. A future caller of `of_recorded` that skips the filter would bring the vanishing-comment bug back.

## Todo

- [ ] Have `of_recorded` take the line-carrying check (e.g. a `has_line` predicate or the `DiffState`) and return None for lines the diff does not carry
- [ ] Drop the call-site filter in `recorded_diff`
- [ ] Fold this into obelus-c52b's single anchorability predicate if that lands first
