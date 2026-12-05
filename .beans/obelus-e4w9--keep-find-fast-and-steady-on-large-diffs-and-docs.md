---
# obelus-e4w9
title: Keep find fast and steady on large diffs and docs
status: todo
type: task
created_at: 2026-12-05T13:34:16Z
updated_at: 2026-12-05T13:34:16Z
---

Spawned by obelus-rmfc (code review suggestions deferred).

- ReviewDiff rebuilds every DiffSpanHighlight for every match on every QueueWindow render (hover, scroll); cache them with the matches and rebuild only when the matches, the current match or the theme change.
- ShownDoc re-sets range highlights on every block on each step; update only the blocks holding the previous and new current match.
- Doc highlight colours are fixed at find time, so a light/dark switch while the bar is open keeps the old colours.
- A doc block over 4 KB parses in the background; a search before it lands misses that block and the count stays stale until the next keystroke. Find again when a block's rendered text changes.
- Stepping always puts the current diff line at the top (DiffState::scroll_to_line); scroll only when it is off screen, which needs gpui-kit to say whether a line is visible.

- [ ] Diff highlights are not rebuilt per frame
- [ ] Doc steps touch only the blocks that change
- [ ] Highlights follow a theme change
- [ ] A late block parse is found
- [ ] Stepping between on-screen matches does not scroll
