---
# obelus-x9va
title: 'Raise in gpui-kit: clamp the pinned file header''s horizontal pin'
status: todo
type: task
created_at: 2026-12-05T15:49:28Z
updated_at: 2026-12-05T15:49:28Z
parent: obelus-yzuw
---

Upstream half of obelus-m69u.

In gpui-component 0.12.0 (and on longbridge/gpui-kit main as of 2026-12-05), `HeaderPlacement::resolve` in crates/component/src/diff/mod.rs cancels the horizontal strip's offset with the raw `-state.horizontal_scroll().offset().x`. `ScrollableMask` (gpui-base scrollable_mask.rs) adds each wheel delta to that offset unclamped and leaves clamping to the strip's prepaint. The pinned header is built in DiffState's render, before that prepaint, so a fast sideways swipe past either edge paints the pinned bar shifted by the overshoot. Nothing re-renders afterwards, so it stays shifted until the next event. Header rows inside the list lay out after the clamp, which is why the bug only shows once a header is pinned (vertical scroll not at the top).

Fix: clamp `pin` to the strip's scrollable range [0, content width - viewport], as `split_offset` already does a few lines above. Add an upstream test: pin a header, swipe sideways by more than the overflow, and assert that the pinned bar's left edge does not move in the frame painted right after the event.

- [ ] Agree with the user how to raise it (issue or PR)
- [ ] Raised with longbridge/gpui-kit
- [ ] Released in a gpui-kit version
