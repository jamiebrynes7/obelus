---
# obelus-92mi
title: Centre the rendered markdown in annotate mode
status: completed
type: task
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T16:24:51Z
parent: obelus-i85v
---

The rendered markdown in an annotate session should sit centred in the content column at a readable width rather than spanning it.

## Summary of Changes

Each block of an annotate session now sits in a row that is centred in the content column. Its text column is capped at READING_WIDTH (720 px), with a margin column to its right.
