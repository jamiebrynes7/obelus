---
# obelus-i85v
title: As a reviewer, I want an annotate document laid out for reading and commenting
status: completed
type: feature
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T16:24:51Z
parent: obelus-255b
---

From the e2e pass on the 5191c77 release build. Markdown annotation mode should read like a document under review, not a full-width page: centred text, comments in a right margin beside what they annotate, a visible mark on commented sections, and a table of contents to move around with. The children are one unit; they share the annotate view's layout.

## Summary of Changes

Annotate mode now reads as a document under review: centred text, comments in a right-hand margin that never reflows the doc, a comment icon that locates a block's comments, and a Contents column sharing the diff file tree's navigator column. The spec's Annotate section is updated to match. See the children for details.

Follow-ups: obelus-htw9 (narrow-pane margin), obelus-9rmb (comment vs annotation naming), obelus-e1e7 (sidebar/navigator width duplication).
