---
# obelus-2vmt
title: 'app: show what each comment is on'
status: todo
type: task
priority: normal
created_at: 2026-12-08T22:08:25Z
updated_at: 2026-12-08T22:08:25Z
parent: obelus-yl34
blocked_by:
    - obelus-dgnl
---

**Spec:** `docs/specs/2026-12-08-comments-column.md` — Layout (Excerpt); Interactions 3

## What to build

Every card in the Comments column carries a one-line muted excerpt of the spot it comments on, as rendered, so it reads without the document beside it. Clicking the excerpt takes the reader to the block.

## Acceptance criteria

- [ ] A comment on a text block shows the first line of its rendered text (e.g. "Decide them", not "- Decide them"), cut with an ellipsis where it overflows
- [ ] A code block shows its first non-blank line; a table cell its rendered text alongside its cell location; a whole table its header cells joined with " · "
- [ ] An image comment shows the `Image` icon then the alt text, or the image's name when the alt text is empty; a region comment keeps its region location
- [ ] A spot with no rendered text shows its kind's name ("Code block", "Table", ...)
- [ ] Unplaced recorded comments show their recorded location, and clicking it does nothing
- [ ] Clicking an excerpt scrolls the document so its block is in view and outlines the block for about 1.5 s

## Constraints

- The excerpt is computed at render time and never stored or sent.
