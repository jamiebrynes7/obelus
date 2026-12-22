---
# obelus-9cuc
title: Find what makes real-app diff frames take 20–110ms in prepaint
status: todo
type: task
created_at: 2026-12-22T19:01:40Z
updated_at: 2026-12-22T19:01:40Z
---

In the real app, scrolling a large diff showed draw p99 14.6ms and worst frames of 20–110ms dominated by prepaint (gpui frame profiler, 2026-12-22). Headless benches of the diff and of the whole app could not reproduce anything above 8.9ms, so the cause is in something the headless runs do not exercise.

Find which view's prepaint is slow during a spike in the real app: gpui's profiler records per-view phases (`ViewPhase`), or take a `sample` timed to spikes. Candidates not reproducible headlessly: comment cards in view, the macOS accessibility adapter, fallback font lookups, and cached views (e.g. `FileTreePane`) re-rendering in prepaint whenever `QueueWindow` notifies.

- [ ] The views responsible for >10ms prepaint frames in the real app are identified, with numbers
- [ ] Follow-up beans filed for each cause

Related: obelus-oxj5, obelus-2oxv.
