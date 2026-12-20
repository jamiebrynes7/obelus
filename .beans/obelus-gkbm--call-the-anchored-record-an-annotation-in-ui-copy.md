---
# obelus-gkbm
title: Call the anchored record an annotation in UI copy and identifiers
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:20:13Z
parent: obelus-04d3
blocked_by:
    - obelus-s0e1
---

Annotation wording, as recorded in `docs/vocabulary.md` (obelus-s0e1): an **annotation** is the anchored record, and its text is its comment. UI copy says annotations too. This settles obelus-heab and obelus-9rmb.

## Scope

- **UI copy:** the "Comments" column header → "Annotations", along with the toggle tooltips and accessibility labels, empty-state text ("No comments" …), and buttons or menus that name the record "comment".
- **Identifiers that name the record as a comment:**
  - `CommentsColumn`, `CommentsList`, `CommentsWidth`, `CommentsEdgeDrag`
  - `EmptyHint::NoComments`, `toggle_located_comments`
  - `ui/comments_column.rs`
  - `commented-block` / `commented-section` element ids
  - `START_COMMENT` / `COMMENT_ON_LINE_SELECTION` where they mean "start an annotation"

  Identifiers that mean the text (`comment`, overall comment) stay.
- **Docs:** `docs/specs/2026-12-08-comments-column.md` gets a dated note, and the agent skills are aligned.
- The column/width types may also be folded by the UI de-dup task; whichever lands second adapts.

## Acceptance criteria

- [ ] No UI string calls the anchored record a "comment".
- [ ] Types and ids for the record say annotation; the text is still `comment`.
- [ ] obelus-heab and obelus-9rmb are completed by this change.
- [ ] Validation passes, and UI scenarios show the new copy.


## Related beans

Settles obelus-heab and obelus-9rmb. obelus-mpsl folds the column width types.
