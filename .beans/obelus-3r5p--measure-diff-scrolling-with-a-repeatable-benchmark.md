---
# obelus-3r5p
title: Measure diff scrolling with a repeatable benchmark
status: completed
type: task
priority: normal
created_at: 2026-12-16T22:35:48Z
updated_at: 2026-12-16T22:58:06Z
parent: obelus-zkkb
blocked_by:
    - obelus-yuiw
---

**Spec:** `docs/specs/2026-12-16-own-the-diff.md` — Testing

## What to build

One command that scrolls the diff component and prints how long its frames take to draw. It drives `obelus-diff` directly, not through obelus, so nothing else in the app affects the numbers.

## Acceptance criteria

- [x] One documented command scrolls a large multi-file patch slowly and fast, in unified and split view, and prints median, 95th-percentile and worst draw time for each
- [x] The benchmark does not depend on obelus-app
- [x] Two runs on the same build are close enough to compare versions; the spread is recorded here
- [x] The baseline is recorded here, with the commit and machine

## Constraints

- It is not run in CI.

## Notes

- gpui-kit's `render_frame` test helper refreshes the window, which turns off view caching. Draw the way the app does (see obelus-re97).
- gpui only caches shaped text from the previous frame, so each frame must reveal new lines to include shaping cost.

## Baseline

Commit ae940fb, MacBook Pro M3 Pro, 1280x800 window, 1200 frames each, middle of three rounds. Medians moved by at most 0.02ms between rounds and p95 by at most 0.4ms; worst frames are noisy.

| View | Scroll | Median | p95 |
| --- | --- | --- | --- |
| unified | 20px a frame | 0.89ms | 0.98ms |
| unified | 300px a frame | 2.50ms | 2.90ms |
| split | 20px a frame | 1.29ms | 1.53ms |
| split | 300px a frame | 3.40ms | 3.82ms |

The gap between slow and fast is the cost of newly revealed lines, mostly text shaping: roughly 0.1ms a line. So on a fast scroll, cheaper row elements alone can save well under half of a frame.

## Summary of Changes

- `scroll-bench`, an example in `obelus-diff`, sends wheel events to the component alone and times layout and paint. It fails if the diff did not scroll.
- The README says how to run it.
