---
# obelus-pwh0
title: Give annotations an identity of their own instead of a gpui ElementId
status: scrapped
type: task
priority: low
created_at: 2026-12-02T19:53:36Z
updated_at: 2026-12-15T15:36:41Z
parent: obelus-255b
---

Entrenched ontology finding from obelus-kmox. AnnotationDraft.id is a gpui ElementId used as render key, and now also as the domain handle for save/edit/cancel/reveal and in Unsendable::UnsavedAnnotation. Consider an AnnotationId newtype, especially before obelus-07ln (doc comments).

## Reasons for Scrapping

Duplicate of obelus-k127, which introduced AnnotationId (drafted or recorded) and moved every annotation identity check and element id onto it.
