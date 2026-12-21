---
# obelus-eiq8
title: Bump gpui-kit to 0.13
status: completed
type: task
priority: normal
created_at: 2026-12-11T16:57:18Z
updated_at: 2026-12-16T14:19:57Z
parent: obelus-yzuw
---

First step of obelus-yzuw (see docs/gpui-kit-fork.md).

Upstream fixes are written against gpui-kit `main` and cherry-picked onto the release obelus is on. The Diff component on `main` is almost the same as in 0.13.0 (as of 2026-12-11 the only diff changes since `v0.13.0` are word-selection fixes), so moving to 0.13.0 first makes those cherry-picks nearly clean.

Bump `gpui-kit` in the root `[workspace.dependencies]` from 0.12.0 to 0.13.0, update `Cargo.lock`, and absorb any API changes so the workspace builds and tests pass. Keep the matching `gpui-pre-platform` pin in step if 0.13 needs a different one. Known diff additions in 0.13: `Diff::horizontal_scrollbar_mode`, owners can observe the viewport and wheel scrolls.

## Todo
- [x] gpui-kit is at 0.13.0 in Cargo.toml and Cargo.lock
- [x] Any 0.12 → 0.13 API changes are absorbed; local validation passes
- [x] UI scenarios render the same as before (or any change is explained and accepted)

## Summary of Changes

- gpui-kit 0.12.0 → 0.13.0, and the gpui-pre-platform pin =0.3.15 → =0.3.16 (what 0.13 requires); Cargo.lock updated.
- gpui-pre 0.3.16 makes opening a window async, so obelus-app's `show_queue_window` now returns `Task<Result<AnyWindowHandle>>`, `start` returns that task once its synchronous setup succeeds, and `open_session_url` rejects a bad URL straight away and returns a task for the rest (the user chose this shape).
- `ObelusApp` tracks the queue window as `QueueWindowSlot::{Closed, Opening, Open}`. Requests that arrive while the window is opening share it; a window-closed observer moves `Open` back to `Closed`; a window that closes before it finishes opening leaves the slot `Closed`.
- main.rs detaches the tasks and logs failures (a failed first open still quits). Tests use the new `test_support::start_and_wait_for_window`; app entry-point helpers (`open_url_of`) now live in `src/test_support/`. The ui-scenarios harness waits for the window to open.
- New tests: concurrent shows share one window, a URL while opening opens in that window, and a window closed mid-open is opened afresh next time.
- All 84 ui-scenarios render pixel-identical before and after.
- Follow-up: obelus-tc8e (pre-existing duplicated start_app helpers).
