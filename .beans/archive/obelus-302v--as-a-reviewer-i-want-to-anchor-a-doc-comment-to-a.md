---
# obelus-302v
title: As a reviewer, I want to anchor a doc comment to a table cell or a nested list item
status: completed
type: feature
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T17:16:19Z
parent: obelus-255b
---

From the e2e pass on the 5191c77 release build. Doc comments anchor to whole blocks today, which is too coarse for tables and nested lists. This likely extends the doc anchor in the protocol, so settle the anchor shape once for both children.

## Summary of Changes

Settled the doc anchor shape once for both children: `file` + `lines` with an optional `columns` range (character columns, 1-based, inclusive), in the protocol, store and spec. Children obelus-pxmn (table cells) and obelus-irfo (nested list items) build on it. Follow-ups: obelus-w30q (re-place recorded comments by quote), obelus-9z2x (say which cell a margin card is on).
