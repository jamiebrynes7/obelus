---
# obelus-oxj5
title: Improve how agents measure performance and guard against regressions
status: draft
type: task
priority: normal
created_at: 2026-12-20T12:04:39Z
updated_at: 2026-12-22T19:01:49Z
---

Measuring obelus-app's frame times is still ad hoc, and nothing stops a frame-time regression from landing. This bean is open-ended. It records what got in the way so far and the directions worth exploring; refine it into concrete work before picking it up.

## What got in the way

From the obelus-l8op investigation (doc frame drops, ~19.5ms -> ~1.3ms a frame), and earlier from obelus-re97 and obelus-3r5p:

- There is no reusable app-level bench. `obelus-diff/examples/scroll-bench.rs` measures only the diff component. l8op wrote a throwaway `doc-scroll-bench` ui-scenario: it added a `park()` to `Harness`, hand-rolled percentiles, read the doc path from an env var and kept the code as a patch in `/tmp` so it could be re-applied for the after-numbers. re97 did similar by hand.
- The throwaway bench did not check that each frame actually scrolled (200 x 300px runs off the end of the doc), unlike `scroll-bench`, which `ensure!`s it moved.
- Getting a real filed doc to bench against meant grepping `~/Library/Application Support/obelus/sessions/`; the `obelus` CLI cannot fetch a session's content.
- The known traps live only in completed bean notes: `render_frame` refreshes the window and turns off view caching (re97); gpui reuses only text shaped in the previous frame (3r5p).
- Profiling with `sample` mostly caught idle and harness time, and the call tree was grepped by hand. samply is not in the devShell.
- Before/after comparison is manual: apply, run, revert, re-run, interleave by hand.
- Regressions are guarded only where a fix happened to add a structural test (re97's file-tree render counter, l8op's "a far block is not in the tree"). Nothing times frames in CI, and nothing suggests every perf fix should land with such a test.

## Directions to explore

- A permanent app-level bench (e.g. a `perf` example over the ui-scenarios `Harness`): named benches for doc and diff scroll, mouse move, idle redraw and resize; generated fixtures plus real inputs; plain `window.draw`; warm-up and rounds; fails if the view did not move; table and JSON output; a long-run mode to profile.
- A way to compare two builds (base ref vs working tree), interleaved.
- A project skill for measuring performance: frame budgets (8.3ms at 120Hz, 16.7ms at 60Hz), the traps above, profiling, and how to record a baseline in a bean.
- A shared test helper that counts work done in one draw (rows/views built), so structural regressions fail `cargo test`: a large doc builds about a screenful of blocks, a mouse move inside a block builds nothing new, a scroll does not re-render the sidebar.
- A flake check that runs each bench for a few frames without timing, so benches do not rot.
- An implementer-skill step: rendering or scrolling changes record before/after numbers and land with a work-per-frame test.
- Open questions: whether to gate CI on wall-clock time at all (shared `macos-latest` VMs are noisy; a loose ceiling would catch order-of-magnitude regressions at the cost of flakes), and whether `obelus` should gain a command to print a filed session's content.

## Notes from the scroll-lag investigation (2026-12-22)

Branch `perf/hang-monitor-probe` keeps the probes as reference (not for merging): gpui frame profiler log with per-phase timings (`OBELUS_FRAME_LOG`), scroll and OS-event-lag log (`OBELUS_SCROLL_LOG`; lag = `NSProcessInfo.systemUptime - NSEvent.timestamp`), hang monitor, notify call-site tags, a CFRunLoop observer, and a headless `bench` ui-scenario with `Harness::park()`.

What worked:
- For anything between the window server and the app, `sudo ktrace dump -b 512 -T 60 <file>` then `ktrace trace -R <file> -p <app> -p WindowServer --ndjson`. No Xcode needed (xctrace is not installed). CFRunLoop wake reasons (0x2111000e: port, reason), display-link callbacks (0x31ca00d1/d2) and `nextDrawable` waits (0x31ca0141/42) are all in there. Map NSEvent timestamps to the trace with `time.time() - CLOCK_UPTIME_RAW`. 60s is about 8GB.
- The Metal HUD showed 120 FPS throughout; frame rate is not the signal for input lag.
- A native AppKit NSScrollView test app is a useful control for "is it the machine?".

What misled:
- The gpui profiler does not record presents without a draw.
- `sample` attributes blocked `nextDrawable` time to waiting; it looked idle.

Last measured real-app diff scroll (with sidebar fixes probed, accessibility off): draw p50 3.55ms, p90 5.13ms, p99 14.6ms; 11% of frames over 5ms, mostly prepaint. Headless bench of the same is about 0.8ms a frame; the gap is unexplained.

Spawned: obelus-alnq (sidebar), obelus-2oxv (gpui drawable latch).

## Diff profiling bench (2026-12-22)

A profiling pass left an uncommitted bench in worktree `.claude/worktrees/agent-aa0c6f2fbb3235a96` (branch `worktree-agent-aa0c6f2fbb3235a96`): `obelus-diff/examples/scroll-phases.rs` (per-phase gpui profiler timings, frames split by new vs seen rows, ping-pongs at the ends and fails if the view stops moving), `scroll-a11y.rs`, the `perf-diff-scroll` ui-scenario (`OTHER_SESSIONS=N`, `PERF_PATCH`), `Harness::draw_frame`/`park`, and `obelus-diff/src/perf_probe.rs` counters. A good starting point for the reusable bench.

Pitfalls it hit: the app example builds obelus-diff with `test-support`, which adds per-line overlay elements that inflate diff cost; hovering the diff triggers a second draw each scroll frame; `pgrep -f` matches the `direnv exec` wrapper, so pick the right pid before `sample`; headless runs background tasks on the main thread, so opening-a-review samples mislead.

Spawned: obelus-ujj7 (one layout node per row), obelus-an2a (warm fallback fonts), obelus-9cuc (real-app prepaint spikes).
