---
# obelus-ujj7
title: Draw each code row in the diff as one layout node
status: todo
type: task
created_at: 2026-12-22T19:01:40Z
updated_at: 2026-12-22T19:01:40Z
---

Each code row in obelus-diff is three layout nodes: an outer `div().id(diff_file_id)`, a `v_flex`, and the `PaintedRow`. gpui lays out every visible list item every frame, so the wrappers cost on every scroll frame.

Measured by a prototype (`PERF_FLAT_ROWS`, headless, 109KB patch, 40px a frame) that returns `PaintedRow` directly when a row has no extras: diff alone p50 0.54 -> 0.47ms (prepaint 0.28 -> 0.23ms); whole app with the sidebar cached 0.75 -> 0.68ms.

Risk: element ids. Without the per-file wrapper, `PaintedRow`'s id must carry the file; check tests and anything that looks rows up by id.

Also seen: when a painted line is wider than the estimate, `record_paint` grows the content width, the list's width changes and gpui drops every item's measured height and hint (possible scrollbar jump). Once per scroll-through, no CPU cost measured. Consider keeping the list width stable in the same change if it falls out naturally; otherwise leave it.

- [ ] A code row with no extras is a single layout node
- [ ] Row element ids stay unique across files
- [ ] Before/after diff scroll frame times recorded here

Related: obelus-oxj5. Prototype and bench: worktree `.claude/worktrees/agent-aa0c6f2fbb3235a96` (until moved into oxj5).
