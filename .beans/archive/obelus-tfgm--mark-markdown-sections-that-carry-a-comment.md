---
# obelus-tfgm
title: Mark markdown sections that carry a comment
status: completed
type: task
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T16:24:51Z
parent: obelus-i85v
---

When a section of a markdown document has a comment, the UI should show it (e.g. a margin marker or a tint on the block) so commented sections are findable at a glance without opening each one.

## Summary of Changes

A block carrying a comment shows a small comment icon at its right edge. Clicking it locates that block's comments (framed tint, scrolled into view); clicking again, or another block's icon, clears or moves that. The block-side bar and connector band were tried in the acceptance pass and replaced by this icon at the reviewer's request. The table of contents also dots an entry whose own section (heading up to the next heading) carries a comment.
