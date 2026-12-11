---
# obelus-kh84
title: Build obelus against a gpui-kit fork through [patch.crates-io]
status: todo
type: task
created_at: 2026-12-11T16:57:30Z
updated_at: 2026-12-11T16:57:30Z
parent: obelus-yzuw
blocked_by:
    - obelus-eiq8
---

Second step of obelus-yzuw. Follows docs/gpui-kit-fork.md.

Set up the fork and point obelus at it, with no gpui-kit changes on it yet, so each upstream change after this is only a topic branch and a cherry-pick.

The user agreed on 2026-12-11 to a public fork `jamiebrynes7/gpui-kit` of `longbridge/gpui-kit`, and to the branch names `obelus/vX.Y.Z` (integration) and `diff/<topic>` (topics).

## Shape
- Fork `longbridge/gpui-kit` to `jamiebrynes7/gpui-kit`.
- Cut `obelus/v0.13.0` from the tag `v0.13.0` and push it.
- Add `[patch.crates-io]` to the root `Cargo.toml` for the whole family obelus resolves: `gpui-kit`, `gpui-base`, `gpui-component`, `gpui-component-macros`, `gpui-kit-assets`, each `{ git = "https://github.com/jamiebrynes7/gpui-kit", branch = "obelus/v0.13.0" }`. Patching only some of them pulls a second `gpui-base` and breaks the types.
- `Cargo.lock` pins the branch's commit. Check that crane fetches it and `nix flake check` passes, and change the flake if it needs anything (for example an output hash for the git source).
- `cargo tree -d` shows no duplicated gpui-kit crate.

## Todo
- [ ] Fork exists and `obelus/v0.13.0` is pushed from `v0.13.0`
- [ ] `[patch.crates-io]` covers the five crates; `Cargo.lock` pins the commit
- [ ] No duplicated gpui-kit crates in `cargo tree -d`
- [ ] Local validation and `nix flake check` pass
