---
# obelus-9rmb
title: Settle comment vs annotation naming across the app
status: todo
type: task
priority: low
created_at: 2026-12-05T16:24:42Z
updated_at: 2026-12-09T11:18:45Z
---

Follow-up from obelus-i85v (ontology review, entrenched). The protocol and drafts call the record an Annotation (AnnotationDraft, AnnotationCard, recorded_annotation) and its text the comment. obelus-i85v added commented-block and commented-section, and obelus-dgnl replaced its CommentMargin with CommentsColumn, CommentsList, EmptyHint::NoComments and toggle_located_comments (ui/comments_column.rs) over cards keyed by the annotation's id. The spec uses both words. Pick a rule (e.g. annotation is the record, comment is its text, UI copy may say comment) and rename the types to match.
