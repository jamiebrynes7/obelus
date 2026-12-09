---
# obelus-xa8h
title: Let a code review's description use the pane's width
status: todo
type: bug
created_at: 2026-12-09T16:05:27Z
updated_at: 2026-12-09T16:05:27Z
parent: obelus-fww2
---

From dogfooding: a diff session's Description panel wraps its text at a narrow column, leaving most of the content pane empty on a wide window. review_description.rs wraps the markdown in `div().max_w(READING_WIDTH)` (markdown.rs, 720px), the cap meant for reading a markdown doc; above a diff it reads as cramped. Let the description fill the pane's width (or decide with the user on a wider cap) and capture before/after with producing-ui-evidence at a wide window size.
