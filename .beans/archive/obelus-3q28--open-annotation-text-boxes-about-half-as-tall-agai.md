---
# obelus-3q28
title: Open annotation text boxes about half as tall again
status: completed
type: task
priority: normal
created_at: 2026-12-03T20:58:22Z
updated_at: 2026-12-03T21:38:06Z
parent: obelus-255b
---

Requested by the user from the end-to-end demo on 2026-12-03.

An opened annotation's text box is too short. Make it about 50% taller when it opens:
- document annotations: `ANNOTATION_ROWS` in crates/obelus-app/src/ui/decision_draft.rs is 2 rows; make it 3;
- diff comments: the `Textarea` in the comment card in crates/obelus-app/src/ui/diff.rs sets no rows and takes gpui-kit's default; give it the same height as document annotations, from one shared constant, so the two don't drift.

Leave the overall comment (`COMMENT_ROWS`, 3) as it is unless it then looks shorter than an annotation.

## Acceptance
- [x] A newly opened document annotation and diff comment are about 50% taller than today, and the same height as each other
- [x] One constant sets that height
- [x] Before and after UI scenario renders show the change

## Summary of Changes

Raised `ANNOTATION_ROWS` in crates/obelus-app/src/ui/decision_draft.rs from 2 to 3, so a newly opened annotation comment box is one row (about 50%) taller.

The bean described two boxes, but the code has one. The diff comment card renders the `TextareaState` that `DecisionDraft::annotate` creates with `.rows(ANNOTATION_ROWS)`, so it already used this constant. Markdown documents show only recorded annotations and have no editable comment box. Changing the single constant covers both bullets. The overall comment (`COMMENT_ROWS`, 3) is now the same height as an annotation, so it was left alone. The user approved the before and after renders (diff-blank-comment, diff-line-comments, decision-with-comment).
