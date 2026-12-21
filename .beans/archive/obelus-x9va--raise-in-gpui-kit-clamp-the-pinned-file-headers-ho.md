---
# obelus-x9va
title: 'Raise in gpui-kit: clamp the pinned file header''s horizontal pin'
status: scrapped
type: task
priority: normal
created_at: 2026-12-05T15:49:28Z
updated_at: 2026-12-16T22:35:48Z
parent: obelus-yzuw
blocked_by:
    - obelus-kh84
---

Upstream half of obelus-m69u.

In gpui-component 0.12.0 (and on longbridge/gpui-kit main as of 2026-12-05), `HeaderPlacement::resolve` in crates/component/src/diff/mod.rs cancels the horizontal strip's offset with the raw `-state.horizontal_scroll().offset().x`. `ScrollableMask` (gpui-base scrollable_mask.rs) adds each wheel delta to that offset unclamped and leaves clamping to the strip's prepaint. The pinned header is built in DiffState's render, before that prepaint, so a fast sideways swipe past either edge paints the pinned bar shifted by the overshoot. Nothing re-renders afterwards, so it stays shifted until the next event. Header rows inside the list lay out after the clamp, which is why the bug only shows once a header is pinned (vertical scroll not at the top).

Fix: clamp `pin` to the strip's scrollable range [0, content width - viewport], as `split_offset` already does a few lines above. Add an upstream test: pin a header, swipe sideways by more than the overflow, and assert that the pinned bar's left edge does not move in the frame painted right after the event.

Landed through the gpui-kit fork (docs/gpui-kit-fork.md). Done once the change is on the integration branch and its upstream PR is open; obelus-dea0 tracks the release.

- [ ] Topic branch `diff/<topic>` from upstream `main`, with a test in upstream's suite
- [ ] Cherry-picked onto the integration branch; obelus's `Cargo.lock` moved to it
- [ ] Upstream PR opened (agreed with the user first)

## Reasons for Scrapping

obelus is taking its own copy of gpui-kit's Diff component (docs/specs/2026-12-16-own-the-diff.md), so this is no longer an upstream change. obelus-m69u makes it in `obelus-diff` and holds these notes.
