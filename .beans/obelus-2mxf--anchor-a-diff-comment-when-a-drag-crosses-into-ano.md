---
# obelus-2mxf
title: Anchor a diff comment when a drag crosses into another hunk
status: todo
type: task
created_at: 2026-12-02T09:52:34Z
updated_at: 2026-12-02T09:52:34Z
---

Spawned by obelus-9eub (code review). A drag over line numbers that runs from one hunk into the next selects lines the patch does not show, so its quote could not be verbatim. LineAnchor::of now anchors nothing for such a selection, so no comment box opens and the reviewer gets no feedback. Restart or clamp the selection at the hunk boundary in ReviewDiff (ui/diff.rs), as is already done when a drag crosses sides, and pin it with a two-hunk fixture.

- [ ] A drag across two hunks anchors a comment on one hunk's lines with a verbatim quote
- [ ] Covered by a gpui test with a two-hunk patch
