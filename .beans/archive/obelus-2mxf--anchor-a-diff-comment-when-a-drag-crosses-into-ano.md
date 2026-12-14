---
# obelus-2mxf
title: Anchor a diff comment when a drag crosses into another hunk
status: completed
type: task
priority: normal
created_at: 2026-12-02T09:52:34Z
updated_at: 2026-12-02T20:38:33Z
---

Spawned by obelus-9eub (code review). A drag over line numbers that runs from one hunk into the next selects lines the patch does not show, so its quote could not be verbatim. LineAnchor::of now anchors nothing for such a selection, so no comment box opens and the reviewer gets no feedback. Restart or clamp the selection at the hunk boundary in ReviewDiff (ui/diff.rs), as is already done when a drag crosses sides, and pin it with a two-hunk fixture.

- [x] A drag across two hunks anchors a comment on one hunk's lines with a verbatim quote
- [x] Covered by a gpui test with a two-hunk patch

## Summary of Changes

A drag over line numbers or from the start-comment marker that crosses from one hunk into the next now restarts at the line it reached, as a drag that crosses sides already did. Moving further into the new hunk then extends from that line, so the comment anchors on that hunk's lines with a verbatim quote. ReviewDiff::carries_every_line_of uses gpui-kit's DiffState::has_line to decide. The line-number restart applies only while a press is held, so cmd-A across hunks still selects everything. Restarting was chosen over clamping because clamping an upward drag would move the drag's anchor: set_selected_lines normalises a range to ascending order. Pinned by gpui tests on a two-hunk fixture for both gestures and for cmd-A. Follow-up: obelus-c52b.
