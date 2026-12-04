---
# obelus-m442
title: Bump gpui-kit to 0.12
status: completed
type: task
priority: normal
created_at: 2026-12-04T19:02:51Z
updated_at: 2026-12-04T19:48:01Z
---

Spawned by obelus-ph8c.

gpui-kit 0.12.0 (released 2026-11-30) adds `DiffFile::source_lines()` (longbridge/gpui-kit#4139). It gives a file's patch lines in unified-view order as `DiffLinePosition`s. obelus-ph8c needs that order to turn a cross-side unified-view selection into per-side old/new line ranges. 0.11 keeps it crate-private (`patch_lines`/`PatchLine` are `pub(crate)`).

Bump `gpui-kit` in the root `[workspace.dependencies]` from 0.11.0 to 0.12, update `Cargo.lock`, and absorb any API changes so the workspace builds and tests green. Keep the matching `gpui-pre-platform` pin in step if 0.12 needs a different one.

## Todo
- [x] gpui-kit is at 0.12 in Cargo.toml and Cargo.lock
- [x] Any 0.11 → 0.12 API changes are absorbed; local validation passes
- [x] UI scenarios render the same as before (or any change is explained)

## Summary of Changes

- gpui-kit 0.11.0 → 0.12.0, and the `gpui-pre-platform` pin =0.3.14 → =0.3.15, which 0.12 requires. 0.12 makes the gpui backend a feature, and we build with `default-features = false`, so the `gpui-pre` feature is now listed explicitly. `gpui-fast` stays in the lockfile only as an unused optional dependency.
- No app code changed. Two upstream changes broke tests:
  - The diff now pins a file header (`sticky_header`, on by default), so `Collapse <path>` can match twice or stay visible after the diff scrolls past the file. The done_view, file_tree and `review-file-tree-file-selected` waits now use signals that stay unambiguous.
  - A source line's text is now its aria value, not its aria label (`ElementSnapshot::value()`).
- `DiffFile::source_lines()` is public in 0.12, which unblocks obelus-ph8c.
- 32 of 33 UI scenarios render pixel-identical in light and dark. `review-file-tree-file-selected` now shows socket.rs's pinned header, at the same scroll position. The user accepted this change.
- Follow-ups: obelus-jgs2 (make the remaining `Collapse <path>` presence checks tolerate the pinned duplicate) and obelus-1t5e (a decided diff opens scrolled 8.5px; this predates the bump).
