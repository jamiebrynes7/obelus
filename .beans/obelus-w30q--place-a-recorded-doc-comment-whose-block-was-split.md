---
# obelus-w30q
title: Place a recorded doc comment whose block was split since by its quote
status: todo
type: task
created_at: 2026-12-05T17:16:14Z
updated_at: 2026-12-05T17:16:14Z
parent: obelus-255b
---

Spawned by obelus-302v. DocAnchor::of_recorded places a recorded annotate anchor only on a block (or table cell) whose lines (and columns) match exactly, and never uses `quote`, although the spec says quote is how an anchor is re-located. obelus-302v split nested list items into blocks of their own, so a decision recorded before it on a parent item (e.g. lines [2, 5]) now lands under the document. Fall back to the block whose source contains the quote, or to overlap with the recorded lines, when exact lines fail; pin the current unplaced behaviour first.
