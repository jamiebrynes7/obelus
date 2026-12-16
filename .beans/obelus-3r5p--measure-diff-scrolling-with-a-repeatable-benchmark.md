---
# obelus-3r5p
title: Measure diff scrolling with a repeatable benchmark
status: todo
type: task
priority: normal
created_at: 2026-12-16T22:35:48Z
updated_at: 2026-12-16T22:35:48Z
parent: obelus-zkkb
blocked_by:
    - obelus-yuiw
---

**Spec:** `docs/specs/2026-12-16-own-the-diff.md` — Testing

## What to build

One command that scrolls the diff component and prints how long its frames take to draw. It drives `obelus-diff` directly, not through obelus, so nothing else in the app affects the numbers.

## Acceptance criteria

- [ ] One documented command scrolls a large multi-file patch slowly and fast, in unified and split view, and prints median, 95th-percentile and worst draw time for each
- [ ] The benchmark does not depend on obelus-app
- [ ] Two runs on the same build are close enough to compare versions; the spread is recorded here
- [ ] The baseline is recorded here, with the commit and machine

## Constraints

- It is not run in CI.

## Notes

- gpui-kit's `render_frame` test helper refreshes the window, which turns off view caching. Draw the way the app does (see obelus-re97).
- gpui only caches shaped text from the previous frame, so each frame must reveal new lines to include shaping cost.
