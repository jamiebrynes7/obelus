---
# obelus-irmn
title: Stop gpui-component's Tree from keeping its own state alive
status: todo
type: bug
priority: low
created_at: 2027-01-01T22:03:51Z
updated_at: 2027-01-01T22:03:51Z
---

gpui-component's `Tree::render` (`crates/component/src/tree.rs`) captures a strong `Entity<TreeState>` in the row closure for the context menu, and gpui-base's `Tree` stores that closure in the same `TreeState`. Every tree drawn once is never released. Since obelus-vwy7 the review's diff no longer leaks with it, but its file names and change markers still do.

- [ ] Hold the state weakly in gpui-component's row closure, with an upstream test
- [ ] Open the upstream PR and carry the change in the fork as `docs/gpui-kit-fork.md` describes
- [ ] Check in obelus that a closed review's `TreeState` is released
