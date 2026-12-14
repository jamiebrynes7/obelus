---
# obelus-xa8h
title: Let a code review's description use the pane's width
status: completed
type: bug
priority: normal
created_at: 2026-12-09T16:05:27Z
updated_at: 2026-12-09T17:00:36Z
parent: obelus-fww2
---

From dogfooding: a diff session's Description panel wraps its text at a narrow column, leaving most of the content pane empty on a wide window. review_description.rs wraps the markdown in `div().max_w(READING_WIDTH)` (markdown.rs, 720px), the cap meant for reading a markdown doc; above a diff it reads as cramped. Let the description fill the pane's width (or decide with the user on a wider cap) and capture before/after with producing-ui-evidence at a wide window size.

## Summary of Changes

The review Description panel no longer wraps its markdown in `max_w(READING_WIDTH)`; the text now wraps at the content pane's width. `READING_WIDTH` is private to markdown.rs, the annotate document being its only user, and the spec's review-description section says the panel wraps at the pane's full width. A new ui-scenario, `review-description-with-the-sidebar-hidden`, shows a long paragraph at the pane's widest; the description scenarios now share their filing setup. No width test: the markdown TextView exposes no queryable geometry, and the user chose to skip a test-only wrapper.
