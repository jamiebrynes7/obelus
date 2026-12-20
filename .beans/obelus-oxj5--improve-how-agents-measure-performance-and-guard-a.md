---
# obelus-oxj5
title: Improve how agents measure performance and guard against regressions
status: draft
type: task
created_at: 2026-12-20T12:04:39Z
updated_at: 2026-12-20T12:04:39Z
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
