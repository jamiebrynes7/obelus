---
# obelus-eiq8
title: Bump gpui-kit to 0.13
status: todo
type: task
created_at: 2026-12-11T16:57:18Z
updated_at: 2026-12-11T16:57:18Z
parent: obelus-yzuw
---

First step of obelus-yzuw (see docs/gpui-kit-fork.md).

Upstream fixes are written against gpui-kit `main` and cherry-picked onto the release obelus is on. The Diff component on `main` is almost the same as in 0.13.0 (as of 2026-12-11 the only diff changes since `v0.13.0` are word-selection fixes), so moving to 0.13.0 first makes those cherry-picks nearly clean.

Bump `gpui-kit` in the root `[workspace.dependencies]` from 0.12.0 to 0.13.0, update `Cargo.lock`, and absorb any API changes so the workspace builds and tests pass. Keep the matching `gpui-pre-platform` pin in step if 0.13 needs a different one. Known diff additions in 0.13: `Diff::horizontal_scrollbar_mode`, owners can observe the viewport and wheel scrolls.

## Todo
- [ ] gpui-kit is at 0.13.0 in Cargo.toml and Cargo.lock
- [ ] Any 0.12 → 0.13 API changes are absorbed; local validation passes
- [ ] UI scenarios render the same as before (or any change is explained and accepted)
