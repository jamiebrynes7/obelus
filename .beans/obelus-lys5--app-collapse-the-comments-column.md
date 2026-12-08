---
# obelus-lys5
title: 'app: collapse the Comments column'
status: todo
type: task
priority: normal
created_at: 2026-12-08T22:08:24Z
updated_at: 2026-12-08T22:08:25Z
parent: obelus-yl34
blocked_by:
    - obelus-dgnl
---

**Spec:** `docs/specs/2026-12-08-comments-column.md` — Layout (Comments column, collapsed); State (hidden); Interactions 1, 2, 4 (opening a collapsed column)

## What to build

The Comments column can be collapsed to a thin strip on the right edge and shown again. Opening a session sets it from whether the session has comments on the document, and any action that needs a comment card in view opens it.

## Acceptance criteria

- [ ] The column's header has a collapse button (`ChevronsRight`); collapsed, the column is a thin strip with a "Show comments" button, showing the comment count beneath it when non-zero
- [ ] Opening a session with document comments (drafted or recorded) shows the column open; opening one without collapses it, whatever it was before
- [ ] After a session opens, toggling the column holds until another session opens; removing the last comment does not collapse it
- [ ] With the column collapsed, commenting on a block, clicking a block's comment mark, or choosing a verdict blocked by unsaved work opens it and reveals the card
- [ ] A ui-scenario shows the collapsed strip over a commented document
