---
# obelus-2o5h
title: Don't scroll when stepping to a diff match already on screen
status: todo
type: task
created_at: 2026-12-15T15:57:10Z
updated_at: 2026-12-15T15:57:10Z
---

Spawned by obelus-e4w9.

Stepping between find matches in a diff always puts the current line at the top (DiffState::scroll_to_line in ReviewDiff::reveal_current_match), even when the match is already on screen. Scroll only when it is off screen.

Waiting on gpui-kit: DiffState in 0.12.0 has no line-visibility query or viewport access, and 1.0.0 only adds top_visible_line(side), with no bottom edge. This needs an 'is this line visible' API (or a scroll-into-view-if-needed) upstream first.

- [ ] Stepping between on-screen matches does not scroll
