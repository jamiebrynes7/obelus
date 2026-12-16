# Comments column for annotated documents

Date: 2026-12-08
Supersedes: docs/specs/2026-11-28-obelus.md §GUI: Obelus.app ("*Annotate layout:*", the
"listed under the document" sentence of the block rules, and "in the margin of a document" for
Done sessions); docs/specs/2026-12-05-image-region-comments.md §App: lightbox ("an annotation
card in the doc margin beside the image's block")

## Why

In an annotate session the document and its comment margin are centred as a pair, so the
document sits off-centre. With the Contents column open, the margin's share of the width also
squeezes the reading column (see the `doc-comments-on-adjacent-blocks-stacked` scenario). The
margin cards are kept level with their blocks by a measure-and-nudge pass (`CommentMargin`),
and that alignment is what ties the comments' width to the document's.

## Decisions

- Comments on a markdown document move out of the margin into a **Comments column** on the
  right of the content pane. "Column" follows the Contents column (`NavigatorColumn`), and
  avoids the word "sidebar", which in the code means the session list.
- Only annotate (markdown) sessions change, pending and Done alike. Diff comments stay inline
  beneath their lines.
- The document gets the remaining width as a pane of its own, and its reading column (720 px at
  most) is always centred in that pane, whatever the Comments column's state.
- Cards are a **list in document order**, not aligned with their blocks. The column scrolls
  independently of the document.
- Every card shows an **excerpt** of what it comments on, so it reads without the document
  beside it.

## Layout

The content pane of an annotate session, left to right: Contents column (unchanged), document
pane (`flex_1`), Comments column.

### Comments column, open

- Width resizable from **240 px to 480 px**, default **320 px**, using a drag handle on its
  **leading** (left) edge. Clamped like `NavigatorWidth`.
- Header: **Comments · N** (N is the number of cards listed), plus a collapse button
  (`ChevronsRight`, newly bundled in `AppIcons`) on the right. This mirrors the Contents
  column's header.
- Body: a vertically scrolling list of cards in document order: by block index, and within a
  block in the draft's or recorded decision's order. Each card is the existing
  `AnnotationCard` or recorded annotation, with an excerpt line above it (see below). Cards on
  the same block are *not* grouped; each carries its own excerpt.
- Recorded annotations whose block can no longer be found come last in the list. In place of an
  excerpt they show their recorded location (`recorded_location`), and their excerpt line
  isn't clickable.
- With no cards, the body shows a muted hint ("Click a block to comment") for a pending
  session, and "No comments" for a Done one.

### Comments column, collapsed

A thin strip on the right edge, like the Contents column's hidden state, holding a show button
(`MessageSquareText` icon, tooltip "Show comments"). The comment count sits under it when
non-zero.

### Excerpt

One muted line: the commented spot's text as rendered (what the reader sees, not markdown
source), cut with an ellipsis where it overflows.

| Anchor | Excerpt |
| --- | --- |
| Text block (paragraph, heading, list item, quote, footnote) | Its rendered text, first line |
| Code block | Its first non-blank line of code |
| Table cell | The cell's rendered text, alongside the card's existing cell location |
| Whole table | The header row's cells, joined with ` · ` |
| Image, or a region of one | The `Image` icon, then the image's alt text, or its name when the alt text is empty; a region comment shows the same, with no location line, since the lightbox outline shows where the region is |
| Rendered text is empty | The block kind's name ("Code block", "Table", ...) |

Rendered text comes from the spot's `TextViewState::rendered_text`, the same source find
searches, so the excerpt matches what is on screen. The excerpt is computed when rendering. It
is never stored or sent: the protocol's `quote` is unchanged.

## State

A window-level `CommentsColumn { hidden: bool, width: CommentsWidth }` sits on `QueueWindow`
beside `navigator_column`.

- **Width** is kept for the life of the window, across sessions.
- **Hidden** is reset each time a session opens: open if the session has any comments on the
  document (drafted for a pending session, recorded for a Done one), collapsed otherwise. After
  that, the user's toggles hold until another session opens. Removing the last comment does
  not collapse it.
- Clicking a block to comment always opens it.

`CommentMargin`'s placement half (group heights, `placed_against`, nudges, overhang) goes away.
Its located and revealing state moves to whatever owns the column's scroll handle.

## Interactions

1. **Clicking a block** (or cell, or the whole-table icon, or a region in the lightbox) to
   comment: opens the column if it is collapsed, inserts the Unsaved card at its place in
   document order, scrolls the column to it and focuses its text box.
2. **Clicking a block's comment mark** (the icon at the block's right edge): opens the column if
   it is collapsed, scrolls it to the first of that block's cards, and frames and tints that
   block's cards as **Located**. Clicking the mark again, or another block's mark, clears or
   moves it, as today.
3. **Clicking a card's excerpt**: scrolls the document so the block is in view, and outlines the
   block for about 1.5 s.
4. **Choosing a verdict while a comment holds unsaved work**: opens the column if it is
   collapsed, then scrolls to that card and focuses it, as today.
5. While the lightbox is open, the region comments it shows are left out of the list, as today.

## Error handling

Nothing new can fail. A recorded annotation whose block cannot be placed is listed last (see
above). An excerpt whose spot has no text falls back to the kind's name. A located or
revealing block that no longer has cards is forgotten, as `forget_all_but` does today.

## Known limits

The window opens at 1280 × 800, which leaves the document pane about 440 px with the session list
and both columns open. Nothing enforces a minimum window width: at 960 px the pane is about 120 px
and the reading column just fills it. No auto-collapse is added.

## Testing seams

- **Unit tests** in `crates/obelus-app`: excerpt per anchor kind (the table above), list order
  including unplaced annotations last, `CommentsWidth` clamping, and the hidden-on-open rule.
- **gpui integration tests** in `crates/obelus-app/tests/` (`comment_on_doc.rs`,
  `markdown_doc.rs`, `decide_session.rs`): clicking a block opens a collapsed column and focuses
  the new card; a comment mark locates its cards in the column; an excerpt click scrolls the
  document; opening a session with or without comments sets the column's state; a resize
  drag clamps.
- **UI scenarios**: the existing `doc-*` and `decided-annotate-session*` scenarios re-render
  against the new layout. Add one with the column collapsed over a commented document, and one
  with the Contents column hidden to show the document centred.
