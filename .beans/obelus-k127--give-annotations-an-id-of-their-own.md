---
# obelus-k127
title: Give annotations an id of their own
status: completed
type: task
priority: normal
created_at: 2026-12-09T11:35:32Z
updated_at: 2026-12-15T15:36:41Z
---

Spawned by obelus-dgnl (ontology review, entrenched). AnnotationDraft.id is a gpui ElementId, and the Comments column now finds a card to reveal by comparing ElementIds (comments_column.rs revealed_index). Recorded annotations' ids, ("recorded-annotation", index), are spelled separately in markdown.rs, diff.rs and lightbox.rs. Introduce an AnnotationId (drafted or recorded) that identity checks match on, and derive the element ids from it.

## Summary of Changes

- New `ui/annotation_id.rs`: `AnnotationId::{Drafted, Recorded}`, the one place annotation element ids are derived (`From<AnnotationId> for ElementId`, plus `listed()` and `child()` for the comments-column and lightbox wrappers).
- `AnnotationDraft.id`, `DecisionDraft` lookups, `Unsendable::UnsavedAnnotation`, every `QueueWindow` annotation action, `ListedCard` and `Revealing::Card` match on `AnnotationId`; markdown, diff and lightbox derive recorded ids from it rather than spelling the string.
- The lightbox's recorded region card is now `Recorded(i).child("region")` instead of the `recorded-region` literal.
- `AnnotationId` is re-exported from `test_support`; the integration tests and UI scenarios use it instead of hand-built tuples.
- Drafts keep the shared enum rather than a separate DraftedId (user decision).
