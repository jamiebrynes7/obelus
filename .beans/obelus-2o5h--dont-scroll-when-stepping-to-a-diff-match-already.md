---
# obelus-2o5h
title: Don't scroll when stepping to a diff match already on screen
status: todo
type: task
priority: normal
created_at: 2026-12-15T15:57:10Z
updated_at: 2026-12-16T22:35:49Z
blocked_by:
    - obelus-1425
---

Spawned by obelus-e4w9.

Stepping between find matches in a diff always puts the current line at the top (DiffState::scroll_to_line in ReviewDiff::reveal_current_match), even when the match is already on screen. Scroll only when it is off screen.

Waiting on gpui-kit: DiffState in 0.12.0 has no line-visibility query or viewport access, and 1.0.0 only adds top_visible_line(side), with no bottom edge. This needs an 'is this line visible' API (or a scroll-into-view-if-needed) upstream first.

- [ ] Stepping between on-screen matches does not scroll

## Now done in obelus-diff

obelus is taking its own copy of the Diff component (docs/specs/2026-12-16-own-the-diff.md), so this change is made there, not upstream. This replaces any step here about waiting for, bumping or raising it in gpui-kit.

`obelus-diff` can expose whether a line is visible, so this no longer waits on gpui-kit.
