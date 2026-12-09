---
# obelus-k127
title: Give annotations an id of their own
status: todo
type: task
created_at: 2026-12-09T11:35:32Z
updated_at: 2026-12-09T11:35:32Z
---

Spawned by obelus-dgnl (ontology review, entrenched). AnnotationDraft.id is a gpui ElementId, and the Comments column now finds a card to reveal by comparing ElementIds (comments_column.rs revealed_index). Recorded annotations' ids, ("recorded-annotation", index), are spelled separately in markdown.rs, diff.rs and lightbox.rs. Introduce an AnnotationId (drafted or recorded) that identity checks match on, and derive the element ids from it.
