---
# obelus-2vmt
title: 'app: show what each comment is on'
status: completed
type: task
priority: normal
created_at: 2026-12-08T22:08:25Z
updated_at: 2026-12-09T12:44:44Z
parent: obelus-yl34
blocked_by:
    - obelus-dgnl
---

**Spec:** `docs/specs/2026-12-08-comments-column.md` — Layout (Excerpt); Interactions 3

## What to build

Every card in the Comments column carries a one-line muted excerpt of the spot it comments on, as rendered, so it reads without the document beside it. Clicking the excerpt takes the reader to the block.

## Acceptance criteria

- [x] A comment on a text block shows the first line of its rendered text (e.g. "Decide them", not "- Decide them"), cut with an ellipsis where it overflows
- [x] A code block shows its first non-blank line; a table cell its rendered text alongside its cell location; a whole table its header cells joined with " · "
- [x] An image comment shows the `Image` icon then the alt text, or the image's name when the alt text is empty; a region comment keeps its region location
- [x] A spot with no rendered text shows its kind's name ("Code block", "Table", ...)
- [x] Unplaced recorded comments show their recorded location, and clicking it does nothing
- [x] Clicking an excerpt scrolls the document so its block is in view and outlines the block for about 1.5 s

## Constraints

- The excerpt is computed at render time and never stored or sent.

## Summary of Changes

Each card in a document's Comments column now carries a one-line muted excerpt of what it is on, computed by a pure `excerpt()` (ui/excerpt.rs) from the doc and each spot's first rendered line: text blocks and code blocks show their first non-blank line, a cell its text (or its image), a whole table its header cells joined by " · ", an image or region its alt text or name with an image icon. Recorded comments whose block is gone show their recorded location instead, and their excerpt isn't clickable. Clicking an excerpt scrolls the doc so the block is in view (`DocRows::bring_block_into_view`) and points the block out with a border for 1.5 s; a window-wide pointing count keeps an earlier click's timer from clearing a later one. Follow-up: obelus-zify.
