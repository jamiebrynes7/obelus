---
# obelus-4c3l
title: Draw images mixed into a paragraph's text
status: todo
type: task
priority: normal
created_at: 2026-12-06T08:05:37Z
updated_at: 2026-12-06T12:43:17Z
parent: obelus-mf3m
---

Spawned by obelus-5h5x, which draws a doc's local images only when a paragraph or table cell holds nothing but images. An image inside a sentence (`See ![icon](icon.png) here`) still renders as its alt text.

Decide how a drawn image sits in flowing text (inline with the line, or broken out below it) and draw it, keeping block comments and find working on the surrounding text.

## Decision

(2026-12-06, with the user) Break out below: the text keeps each image's alt text in place, and the paragraph's local images are drawn in an image row beneath it, reusing the standalone image row, so lightbox, region outlines, find and block comments all keep working.
