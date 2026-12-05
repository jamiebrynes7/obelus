---
# obelus-mnfj
title: Offer gpui-kit a DiffFile accessor that gives a context row both positions
status: todo
type: task
priority: normal
created_at: 2026-12-04T21:49:45Z
updated_at: 2026-12-05T15:49:28Z
blocked_by:
    - obelus-n4nb
---

Spawned by obelus-ph8c.

`DiffFile::source_lines()` (gpui-kit 0.12) reports a context line once, at its modified position, and reports an added line the same way, so obelus can't tell them apart or learn a context line's old number. Two consequences in obelus-ph8c:
- a unified-view selection across sides counts context lines on the `new` side only;
- a line-number drag that starts on a context line's **old** number and moves to an added line restarts instead of spanning, because that Original position can't be placed in patch order.

Offer longbridge/gpui-kit a small `DiffFile` accessor that gives each patch row both positions (same shape as #4139). Once it's released, use it in `LineAnchor::of` (crates/obelus-app/src/ui/annotation.rs) so both cases work, and decide whether `old` should then include context lines.

- [ ] obelus uses it once released
