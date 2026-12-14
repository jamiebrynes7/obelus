---
# obelus-tgsm
title: Keep a diff's line selection on one side in one place
status: completed
type: task
priority: normal
created_at: 2026-12-02T20:20:46Z
updated_at: 2026-12-04T21:50:49Z
parent: obelus-ph8c
---

Spawned by obelus-c1dh (pre-existing, found by its ontological review).

The rule that a line selection stays on one side of a review diff is enforced in three places: `ReviewDiff`'s `_selection_kept_on_one_side` subscription (crates/obelus-app/src/ui/diff.rs), `LineAnchor::of` (annotation.rs) and `MarkerSelection::extend_to` (marker_selection.rs). Give the rule one owner.

## Todo
- [x] The one-side rule is stated once

Folded into obelus-ph8c on 2026-12-04 (now its parent). It lands in that bean's PR, after obelus-m442 bumps gpui-kit to 0.12.

## Summary of Changes

The one-side rule became an anchorability rule with one owner, `ReviewDiff::anchor_of` (crates/obelus-app/src/ui/diff.rs): a selection is anchorable when it is on one side, or crosses sides in unified view, with every line carried. The `_selection_kept_on_one_side` subscription is gone, `MarkerSelection::extend_to` no longer checks sides, and `LineAnchor::of` only builds the anchor. Landed with obelus-ph8c.
