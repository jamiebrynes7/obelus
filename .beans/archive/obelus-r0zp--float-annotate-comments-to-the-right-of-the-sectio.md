---
# obelus-r0zp
title: Float annotate comments to the right of the section they annotate
status: completed
type: task
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T16:24:51Z
parent: obelus-i85v
---

In annotate mode, a comment should sit in a right-hand margin beside the highlighted block it belongs to, not inline in the document flow.

## Summary of Changes

Comments sit in a right-hand margin, level with their block, and never reflow the document. Each block's comment group is absolutely positioned inside the margin column. CommentMargin (ui/comment_margin.rs) measures group heights and block tops from the previous frame. It nudges a group below the one above when they would overlap, and redraws on the next frame until the layout settles. A trailing spacer covers groups that overhang the last block. Opening a comment, or choosing a verdict with one unsaved, scrolls it into view once its place has settled. DocRows (ui/doc_rows.rs) owns the rule that the doc's scroll rows start with one row per block. Saved comment cards now put Edit and Remove in their own row, so the comment gets the full width.
