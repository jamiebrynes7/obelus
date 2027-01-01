---
# obelus-vwy7
title: obelus-app's memory grows as sessions are viewed
status: completed
type: bug
priority: high
created_at: 2027-01-01T21:44:49Z
updated_at: 2027-01-01T22:02:58Z
---

obelus-app reached 4 GB before being killed, and after a restart grew from ~150 MB to 511 MB in 3.5 hours.

Measured on the running app (pid 73988): 373 MB live across 840k allocations in the Rust heap (6% fragmentation), 95 MB IOSurface. `leaks` finds only 176 bytes unreachable, so the memory is still referenced.

- [x] Find what holds the memory
- [x] Reproduce it in a test
- [x] Fix it
- [x] Review

## Cause

gpui-base's `Tree` stores its row closure in `TreeState` on every render, and gpui-component's `Tree` captures a strong `Entity<TreeState>` in that closure. Every file tree drawn therefore keeps itself alive. The closure obelus passes in held a strong `Entity<DiffState>`, so each opened review leaked its whole diff, including when the same review was reopened.

## Fix

`file_tree` holds the `DiffState` weakly. Opening three ~200 KB reviews took 39, 47, 55 MB before and stays at 39 MB after (debug build).

## Not fixed here

- The `TreeState` itself (file names, change markers) still leaks per opened review. It needs a weak handle in gpui-component's `tree.rs`.
- gpui caches every decoded image until `remove_asset`, which obelus never calls. Found by reading the code, size not measured.

## Summary of Changes

`file_tree` holds the review's `DiffState` through a `WeakEntity`, so a leaked file tree no longer keeps the diff alive. A regression test in `window.rs` checks that a review's diff is released once another session is shown.
