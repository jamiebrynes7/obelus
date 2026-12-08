---
# obelus-dgnl
title: 'app: list a document''s comments in a Comments column'
status: todo
type: task
created_at: 2026-12-08T22:08:24Z
updated_at: 2026-12-08T22:08:24Z
parent: obelus-yl34
---

**Spec:** `docs/specs/2026-12-08-comments-column.md` — Decisions; Layout (Comments column, open); State (width, and the removal of the margin's placement); Interactions 1, 2, 4, 5 (all but opening a collapsed column)

## What to build

In an annotate session, pending or Done, the document's reading column sits centred in a pane of its own, and the document's comments are listed in document order in a Comments column on the right of the content pane. The column scrolls on its own, is resized from its leading edge, and its header reads "Comments · N". The margin beside the document, with its measure-and-nudge placement, is gone. Locating a block's comments, focusing a new comment, and revealing unsaved work when a verdict is chosen all now work against the column.

## Acceptance criteria

- [ ] With the Contents column open or hidden, the reading column's horizontal centre is the document pane's centre (no space reserved for a margin)
- [ ] Comments are listed in the Comments column ordered by block, then in the draft's or recorded decision's order within a block; recorded comments whose block can't be found come last
- [ ] The header reads "Comments · N", N being the number of cards listed
- [ ] With no comments, the column shows "Click a block to comment" for a pending session and "No comments" for a Done one
- [ ] Dragging the column's leading edge resizes it, clamped to 240–480 px (default 320), and the width carries over to the next session opened in the window
- [ ] Clicking a block's comment mark scrolls the column to that block's first card and frames its cards as Located; clicking it again clears that
- [ ] Commenting on a block, cell, whole table or image region adds the Unsaved card at its place in the list, scrolls the column to it and focuses it
- [ ] Choosing a verdict while a comment holds unsaved work scrolls the column to that card and focuses it
- [ ] While the lightbox is open, the region comments it shows are left out of the list
- [ ] The doc and decided-annotate ui-scenarios render against the new layout, plus a new one with the Contents column hidden showing the document centred

## Constraints

- Diff comments stay inline beneath their lines.
- The protocol and the stored annotations (including `quote`) are unchanged.
