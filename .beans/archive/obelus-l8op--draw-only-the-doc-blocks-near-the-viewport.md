---
# obelus-l8op
title: Draw only the doc blocks near the viewport
status: completed
type: bug
priority: high
created_at: 2026-12-20T10:27:15Z
updated_at: 2026-12-20T11:52:10Z
---

Scrolling or moving the mouse over a large markdown doc drops frames. On the 719-line code organization and style audit (ob-7k0sxj), every draw takes ~19.5ms median (headless, 1280x800), whether scrolling 20px or 300px a frame, or only moving the mouse: over budget at 60Hz (16.7ms) and far over at 120Hz (8.3ms).

Cause: `annotate_view` (crates/obelus-app/src/ui/markdown.rs) puts every block in one `overflow_y_scroll` div, so gpui lays out, prepaints and paints every block (each table cell its own element) on every frame, off-screen ones included. The profile is flat across style refinement, taffy layout, hitboxes and element state; building the element tree is ~15% of a frame. Mouse moves redraw too, because each block's group-hover outline changes as the pointer crosses blocks.

Fix: render the blocks through gpui's `list` (ListState), which lays out only blocks near the viewport and remembers the measured heights of the rest.

## Acceptance criteria

- [x] The doc's blocks render through a gpui `list`; only blocks near the viewport are laid out and painted
- [x] Contents entries, comment locate, the decision flow's scroll-to-block, and find's reveal of a line inside a block (including one far off-screen) still land where they did
- [x] A block whose height changes (image loads, a late background parse, a comment opening) is re-measured, so nothing overlaps or leaves a gap
- [x] Before/after numbers from the headless doc scroll bench on the audit doc are recorded here

## Notes

- Bench patch (temporary ui-scenarios scenario `doc-scroll-bench`, reads BENCH_DOC): /tmp/obelus-perf/doc-scroll-bench.patch. Doc: /tmp/obelus-perf/audit.md.
- Baseline at ad0b7a2: scroll 20px median 19.66ms p95 22.41ms; scroll 300px 19.53/20.62ms; mouse move 19.49/21.26ms.

## After

Same bench, same machine, on this branch: scroll 20px median 1.58ms p95 2.22ms; scroll 300px 1.07/2.44ms; mouse move 1.06/1.08ms (from ~19.5ms median in all three).

All 34 doc, annotate and lightbox ui-scenarios render byte-identical before and after.

## Decisions

- Accessibility: off-screen blocks leave the accessibility tree, so VoiceOver reaches only the blocks near the viewport. Accepted (user's call at review); the contents column still lists and jumps to every heading.
- Find: a revealed match is scrolled to the nearest edge of the doc by gpui's list, no longer centred. Accepted (user's call at review).
- Resizing the window or a column still re-measures every block on each frame of the drag (gpui's list invalidates all heights on a width change), so resize frames stay at the old cost. This bean does not fix resize.

## Summary of Changes

- The markdown doc renders its blocks through gpui's `list` (ListState with measure_all, owned by ShownDoc), so only blocks near the viewport are laid out and painted. Rows are built in a `cx.processor` callback from the live ShownDoc and an owned BlockViewInputs snapshot; spacing moved to the bottom of the previous row so a row's top is its block's top.
- BlockScroller (was DocRows) scrolls the list: scroll_block_to_top, bring_block_into_view(block, Fit::Whole | Fit::Partly); a block taller than the viewport scrolls to its top. Find brings the match's block on screen before revealing the line.
- Blocks are re-measured when an image loads, when a text's rendered text changes, and (from a window-bounds observer in QueueWindow) when the scale factor changes.
- OutlinedRegions owns its regions; QueueWindow's subscriptions sit in one _subscriptions vec.
- Draw time on the 719-line audit doc: ~19.5ms -> 1.1-1.6ms median. 34 doc/annotate/lightbox scenarios render byte-identical. Reviewed and approved in obelus (ob-dcww1p).
