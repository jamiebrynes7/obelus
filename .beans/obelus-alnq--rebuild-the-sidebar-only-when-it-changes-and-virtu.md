---
# obelus-alnq
title: Rebuild the sidebar only when it changes, and virtualize the Done list
status: todo
type: task
priority: normal
created_at: 2026-12-22T18:27:15Z
updated_at: 2026-12-22T19:01:49Z
---

Slow frames while scrolling a diff come partly from the sidebar: every QueueWindow render rebuilds the whole sidebar, and the Done list builds a row for every decided session. Slow frames matter beyond their own cost: one over-budget frame can latch the Metal drawable pipeline (see the gpui drawable latch bug), after which scroll input lags by hundreds of ms.

Probed on branch `perf/hang-monitor-probe` (commits 7a976ac, 49f398e; env-gated `OBELUS_VIRTUAL_DONE`, `OBELUS_CACHE_SIDEBAR`). With both on, plus accessibility off, draw p99 fell to about 7–8ms from long sidebar-driven tails. Rebuild cleanly from main; do not cherry-pick the probe code (it logs backtraces and is env-gated).

- [ ] The Done list renders through `uniform_list`, building only visible rows
- [ ] The sidebar is its own view entity, so a QueueWindow render that does not change the sidebar does not rebuild it
- [ ] Scrolling the sidebar's own list does not notify QueueWindow
- [ ] The relative-time refresh timer redraws only what shows relative times, not the whole window
- [ ] Tests pin each of the above with the `renders::count_*` style counters
- [ ] Before/after frame times on a diff scroll recorded here

Related: obelus-oxj5.

## Measured headlessly (2026-12-22)

Whole-app diff scroll, 109KB patch, 40px a frame: 1 session p50 0.70ms; 130 sessions p50 2.00ms, p99 2.44ms (request_layout 0.68, prepaint 0.50, paint 0.59ms). A `sample` at 130 sessions: taffy layout 39.5% and sidebar rendering 12.3% of the main thread. A prototype that renders the sidebar through `AnyView::cached` like `FileTreePane` (`PERF_CACHED_SIDEBAR` in worktree `.claude/worktrees/agent-aa0c6f2fbb3235a96`): p50 2.00 -> 0.72ms, p99 2.44 -> 1.07ms. The header could get the same treatment.
