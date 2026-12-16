---
# obelus-mnfj
title: Span a selection across a context line's old number and an added line
status: todo
type: task
priority: normal
created_at: 2026-12-04T21:49:45Z
updated_at: 2026-12-16T22:35:48Z
blocked_by:
    - obelus-1425
---

Spawned by obelus-ph8c.

`DiffFile::source_lines()` (gpui-kit 0.12) reports a context line once, at its modified position, and reports an added line the same way, so obelus can't tell them apart or learn a context line's old number. Two consequences in obelus-ph8c:
- a unified-view selection across sides counts context lines on the `new` side only;
- a line-number drag that starts on a context line's **old** number and moves to an added line restarts instead of spanning, because that Original position can't be placed in patch order.

Offer longbridge/gpui-kit a small `DiffFile` accessor that gives each patch row both positions (same shape as #4139). Once it's on the gpui-kit integration branch (obelus-n4nb, docs/gpui-kit-fork.md), use it in `LineAnchor::of` (crates/obelus-app/src/ui/annotation.rs) so both cases work, and decide whether `old` should then include context lines.

- [ ] obelus uses it

## Now done in obelus-diff

obelus is taking its own copy of the Diff component (docs/specs/2026-12-16-own-the-diff.md), so this change is made there, not upstream. This replaces any step here about waiting for, bumping or raising it in gpui-kit.

Notes moved from obelus-n4nb:

`DiffFile::source_lines()` reports a context line once, at its modified position, the same way as an added line. Offer a small `DiffFile` accessor that gives each patch row both positions (same shape as gpui-kit #4139).
