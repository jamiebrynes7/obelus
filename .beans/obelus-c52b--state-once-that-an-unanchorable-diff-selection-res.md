---
# obelus-c52b
title: State once that an unanchorable diff selection restarts where the drag reached
status: completed
type: task
priority: normal
created_at: 2026-12-02T20:37:45Z
updated_at: 2026-12-04T21:50:49Z
parent: obelus-ph8c
---

Spawned by obelus-2mxf (ontological review, entrenched; deepens obelus-tgsm and obelus-hjan).

A diff line selection that cannot be anchored restarts at the line the drag reached. After obelus-2mxf that rule is enforced in four places, split by gesture and by reason: the cross-side subscription in ReviewDiff::new and the gap restart in ReviewDiff::follow_line_number_selection (line-number drag), and MarkerSelection::extend_to and ReviewDiff::extend_marker_selection_to (marker drag), all in crates/obelus-app/src/ui/. The cross-side restart applies to any SelectionChanged, but the gap restart applies only while a line-number press is held. LineAnchor::of (annotation.rs) then checks again, from the quote's line count, that the range covers only carried lines.

Give the rule one predicate (one side, every line carried per DiffState::has_line) and one place per gesture, ideally once ReviewDiff subscribes to its own DiffState (obelus-hjan). Do this together with obelus-tgsm or fold it into that bean.

- [x] One predicate decides whether a diff line selection can be anchored
- [x] Both gestures restart through it

Folded into obelus-ph8c on 2026-12-04 (now its parent). It lands in that bean's PR, after obelus-m442 bumps gpui-kit to 0.12.

## Summary of Changes

`ReviewDiff::anchor_of` is the one predicate: one side, or cross-side in unified view, with every line carried per `DiffState::has_line`. The line-number drag (`follow_line_number_selection`) and the marker drag (`extend_marker_selection_to`) each restart through it in one place. Anchor creation and recorded placement use the same carried-lines check, and `LineAnchor::of` no longer counts quote lines. Landed with obelus-ph8c.
