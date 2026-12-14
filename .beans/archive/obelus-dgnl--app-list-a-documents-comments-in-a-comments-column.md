---
# obelus-dgnl
title: 'app: list a document''s comments in a Comments column'
status: completed
type: task
priority: normal
created_at: 2026-12-08T22:08:24Z
updated_at: 2026-12-09T11:35:47Z
parent: obelus-yl34
---

**Spec:** `docs/specs/2026-12-08-comments-column.md` — Decisions; Layout (Comments column, open); State (width, and the removal of the margin's placement); Interactions 1, 2, 4, 5 (all but opening a collapsed column)

## What to build

In an annotate session, pending or Done, the document's reading column sits centred in a pane of its own, and the document's comments are listed in document order in a Comments column on the right of the content pane. The column scrolls on its own, is resized from its leading edge, and its header reads "Comments · N". The margin beside the document, with its measure-and-nudge placement, is gone. Locating a block's comments, focusing a new comment, and revealing unsaved work when a verdict is chosen all now work against the column.

## Acceptance criteria

- [x] With the Contents column open or hidden, the reading column's horizontal centre is the document pane's centre (no space reserved for a margin)
- [x] Comments are listed in the Comments column ordered by block, then in the draft's or recorded decision's order within a block; recorded comments whose block can't be found come last
- [x] The header reads "Comments · N", N being the number of cards listed
- [x] With no comments, the column shows "Click a block to comment" for a pending session and "No comments" for a Done one
- [x] Dragging the column's leading edge resizes it, clamped to 240–480 px (default 320), and the width carries over to the next session opened in the window
- [x] Clicking a block's comment mark scrolls the column to that block's first card and frames its cards as Located; clicking it again clears that
- [x] Commenting on a block, cell, whole table or image region adds the Unsaved card at its place in the list, scrolls the column to it and focuses it
- [x] Choosing a verdict while a comment holds unsaved work scrolls the column to that card and focuses it
- [x] While the lightbox is open, the region comments it shows are left out of the list
- [x] The doc and decided-annotate ui-scenarios render against the new layout, plus a new one with the Contents column hidden showing the document centred

## Constraints

- Diff comments stay inline beneath their lines.
- The protocol and the stored annotations (including `quote`) are unchanged.

## Summary of Changes

A markdown document's comments now sit in a Comments column on the right of the content pane (ui/comments_column.rs), not in a margin beside the document. The column is resizable from its leading edge (240–480 px, default 320, kept across sessions) and headed 'Comments · N'. Cards are listed by block, then in draft or decision order, with unplaced recorded comments last. When empty it shows 'Click a block to comment' while the draft takes comments and 'No comments' otherwise. The document is a pane of its own, and its reading column is centred in it.

CommentMargin's measure-and-nudge placement is gone. Its located and revealing state moved to CommentsList on ShownDoc, which owns the column's scroll handle. Reveal targets a card by its annotation id, or a block's first card when located, so a new comment, a located block and a verdict blocked by unsaved work all scroll the column. The Contents column's header became ui/column.rs's column_header, shared by both columns.

By the user's decision, the window opens at 1280×800 (was 960×640), so the document keeps a readable width with both columns open. The ui-scenarios and the producing-ui-evidence skill follow that size, and the spec's Known limits now name it.

Follow-ups: obelus-k127 (an AnnotationId), obelus-9bj8 (typing after a block click in tests). Updated obelus-e1e7, obelus-9rmb and obelus-jrze; scrapped obelus-htw9.
