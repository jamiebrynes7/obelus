---
# obelus-4c3l
title: Draw images mixed into a paragraph's text
status: completed
type: task
priority: normal
created_at: 2026-12-06T08:05:37Z
updated_at: 2026-12-06T13:03:07Z
parent: obelus-mf3m
---

Spawned by obelus-5h5x, which draws a doc's local images only when a paragraph or table cell holds nothing but images. An image inside a sentence (`See ![icon](icon.png) here`) still renders as its alt text.

Decide how a drawn image sits in flowing text (inline with the line, or broken out below it) and draw it, keeping block comments and find working on the surrounding text.

## Decision

(2026-12-06, with the user) Break out below: the text keeps each image's alt text in place, and the paragraph's local images are drawn in an image row beneath it, reusing the standalone image row, so lightbox, region outlines, find and block comments all keep working.

## Summary of Changes

A paragraph's or table cell's images are now classified once, at parse time, as SpotImages::{None, Standalone, InText}. Only local, defined images with an attachment count (MarkdownDoc::parse_with_attachments), so an image is marked and drawn exactly when it can be shown. An image beside text (InText) keeps the text as a text view, so block comments and find are unchanged; its place is marked as 🖼 plus its italic alt text, and the image is drawn in the standalone image row below the text, so the lightbox and region outlines work on it. An unattached or remote image stays as plain alt text. Unit tests cover the classification and marking; an integration test covers the lightbox and block comment on a mixed paragraph; scenario doc-image-in-a-sentence renders it.
