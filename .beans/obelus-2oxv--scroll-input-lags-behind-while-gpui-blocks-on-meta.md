---
# obelus-2oxv
title: Scroll input lags behind while gpui blocks on Metal drawables
status: draft
type: bug
created_at: 2026-12-22T18:27:15Z
updated_at: 2026-12-22T18:27:15Z
---

Scrolling a diff sometimes turns floaty: input lags 100–570ms behind the trackpad until scrolling stops. Root cause found with a kernel trace (`sudo ktrace dump`) on 2026-12-22:

1. One slow frame (8–14ms at 120Hz) leaves all three CAMetalLayer drawables in use.
2. From then on every display-link frame blocks the main thread in `-[CAMetalLayer nextDrawable]` (median 5.6ms a frame, none in healthy stretches), so each frame fills the whole refresh. The state sustains itself until a frame is skipped.
3. With the display-link timer always due, AppKit's event pump takes one input event per frame; the trackpad sends more, so input queues up.

Evidence: the main thread's run loop was woken by the WindowServer event port 6 times in 3.5s while latched vs 292 times healthy; a single 27ms frame broke the latch and 731 queued messages drained at once. A probe that skips one frame after a blocked `nextDrawable` cut lag p99 from 354ms+ to 6ms (31 latches in ~2,000 frames, each broken immediately) and felt smooth to the user. Upstream would not take that heuristic.

Upstream fix: zed-industries/gpui PR #728 (acquire drawables off the main thread; stacked on #731), merged 2026-12-17, not yet in any gpui release (gpui 0.3.0 predates it). gpui-kit 1.x pins official `gpui =0.3.0`; obelus is on gpui-kit 0.13 with `gpui-pre` 0.3.16 snapshots, which have stopped. Decision: wait for upstream rather than fork gpui.

- [ ] A gpui release after 0.3.0 includes #728 and #731
- [ ] A gpui-kit release pins that gpui
- [ ] obelus moves to that gpui-kit (0.13 -> 1.x, gpui-pre -> official gpui) per docs/gpui-kit-fork.md
- [ ] Scrolling a large diff no longer goes floaty; a ktrace or frame log shows no repeated `nextDrawable` waits

Related: zed-industries/gpui#233, #682, #248; obelus-oxj5.
