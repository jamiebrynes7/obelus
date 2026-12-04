---
# obelus-m442
title: Bump gpui-kit to 0.12
status: todo
type: task
created_at: 2026-12-04T19:02:51Z
updated_at: 2026-12-04T19:02:51Z
---

Spawned by obelus-ph8c.

gpui-kit 0.12.0 (released 2026-11-30) adds `DiffFile::source_lines()` (longbridge/gpui-kit#4139). It gives a file's patch lines in unified-view order as `DiffLinePosition`s. obelus-ph8c needs that order to turn a cross-side unified-view selection into per-side old/new line ranges. 0.11 keeps it crate-private (`patch_lines`/`PatchLine` are `pub(crate)`).

Bump `gpui-kit` in the root `[workspace.dependencies]` from 0.11.0 to 0.12, update `Cargo.lock`, and absorb any API changes so the workspace builds and tests green. Keep the matching `gpui-pre-platform` pin in step if 0.12 needs a different one.

## Todo
- [ ] gpui-kit is at 0.12 in Cargo.toml and Cargo.lock
- [ ] Any 0.11 → 0.12 API changes are absorbed; local validation passes
- [ ] UI scenarios render the same as before (or any change is explained)
