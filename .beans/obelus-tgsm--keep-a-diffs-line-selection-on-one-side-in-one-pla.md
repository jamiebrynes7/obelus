---
# obelus-tgsm
title: Keep a diff's line selection on one side in one place
status: todo
type: task
created_at: 2026-12-02T20:20:46Z
updated_at: 2026-12-02T20:20:46Z
---

Spawned by obelus-c1dh (pre-existing, found by its ontological review).

The rule that a line selection stays on one side of a review diff is enforced in three places: `ReviewDiff`'s `_selection_kept_on_one_side` subscription (crates/obelus-app/src/ui/diff.rs), `LineAnchor::of` (annotation.rs) and `MarkerSelection::extend_to` (marker_selection.rs). Give the rule one owner.

## Todo
- [ ] The one-side rule is stated once
