---
# obelus-lys5
title: 'app: collapse the Comments column'
status: completed
type: task
priority: normal
created_at: 2026-12-08T22:08:24Z
updated_at: 2026-12-09T12:00:28Z
parent: obelus-yl34
blocked_by:
    - obelus-dgnl
---

**Spec:** `docs/specs/2026-12-08-comments-column.md` — Layout (Comments column, collapsed); State (hidden); Interactions 1, 2, 4 (opening a collapsed column)

## What to build

The Comments column can be collapsed to a thin strip on the right edge and shown again. Opening a session sets it from whether the session has comments on the document, and any action that needs a comment card in view opens it.

## Acceptance criteria

- [x] The column's header has a collapse button (`ChevronsRight`); collapsed, the column is a thin strip with a "Show comments" button, showing the comment count beneath it when non-zero
- [x] Opening a session with document comments (drafted or recorded) shows the column open; opening one without collapses it, whatever it was before
- [x] After a session opens, toggling the column holds until another session opens; removing the last comment does not collapse it
- [x] With the column collapsed, commenting on a block, clicking a block's comment mark, or choosing a verdict blocked by unsaved work opens it and reveals the card
- [x] A ui-scenario shows the collapsed strip over a commented document

## Summary of Changes

The Comments column can be hidden: a ChevronsRight button in its header collapses it to a strip on the right edge, with a 'Show comments' button and the comment count beneath it. When a doc session's content is shown, CommentsColumn::for_opened_session opens the column if the session has comments on the document, drafted or recorded, and hides it otherwise. OpenSession::resolve now reports Resolved::Shown, so a load that arrives late does not reset the user's toggle. Commenting on a spot or an image region, clicking a block's comment mark, and choosing a verdict blocked by unsaved work all open the column. Clicking the mark of a block that is still Located while the column is hidden opens the column and keeps the block Located. column_header now takes a required toggle. obelus-e1e7 has been widened to cover the duplicated hide/show half.
