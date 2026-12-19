---
# obelus-rep4
title: Call the line selection "line selection" in the specs
status: completed
type: task
priority: low
created_at: 2026-12-19T15:44:09Z
updated_at: 2026-12-19T16:16:01Z
parent: obelus-zkkb
---

Spawned by obelus-r6tx's ontology review.

The code now says "line selection" for lines chosen by line-number clicks, drags or the keyboard, and "text selection" for gpui-kit's character selection. docs/specs/2026-11-28-obelus.md still calls the line selection just "selection" (around lines 122-126 and 331), so the spec and the code use different words.

- [x] Use "line selection" in the specs wherever they mean the line concept

## Summary of Changes

Done on obelus-r6tx's branch, as the user asked in its code review. docs/specs/2026-11-28-obelus.md says "line selection" for the diff's selection (the annotation anchor rules and the review pane's shift-press). docs/specs/2026-12-16-own-the-diff.md says the crate holds "line and text selection" and names obelus-29ft "line selection styling". "Anchor selection" in the testing section stays, since it covers every kind of anchor.
