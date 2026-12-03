---
# obelus-3q28
title: Open annotation text boxes about half as tall again
status: todo
type: task
priority: normal
created_at: 2026-12-03T20:58:22Z
updated_at: 2026-12-03T20:58:22Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

An opened annotation's text box is too short. Make it about 50% taller when it opens:
- document annotations: `ANNOTATION_ROWS` in crates/obelus-app/src/ui/decision_draft.rs is 2 rows; make it 3;
- diff comments: the `Textarea` in the comment card in crates/obelus-app/src/ui/diff.rs sets no rows and takes gpui-kit's default; give it the same height as document annotations, from one shared constant, so the two don't drift.

Leave the overall comment (`COMMENT_ROWS`, 3) as it is unless it then looks shorter than an annotation.

## Acceptance
- [ ] A newly opened document annotation and diff comment are about 50% taller than today, and the same height as each other
- [ ] One constant sets that height
- [ ] Before and after UI scenario renders show the change
