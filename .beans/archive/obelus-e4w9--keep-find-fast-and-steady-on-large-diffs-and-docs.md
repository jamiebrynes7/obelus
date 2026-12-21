---
# obelus-e4w9
title: Keep find fast and steady on large diffs and docs
status: completed
type: task
priority: normal
created_at: 2026-12-05T13:34:16Z
updated_at: 2026-12-15T16:13:29Z
---

Spawned by obelus-rmfc (code review suggestions deferred).

- ReviewDiff rebuilds every DiffSpanHighlight for every match on every QueueWindow render (hover, scroll); cache them with the matches and rebuild only when the matches, the current match or the theme change.
- ShownDoc re-sets range highlights on every block on each step; update only the blocks holding the previous and new current match.
- Doc highlight colours are fixed at find time, so a light/dark switch while the bar is open keeps the old colours.
- A doc block over 4 KB parses in the background; a search before it lands misses that block and the count stays stale until the next keystroke. Find again when a block's rendered text changes.

- [x] Diff highlights are not rebuilt per frame
- [x] Doc steps touch only the blocks that change
- [x] Highlights follow a theme change
- [x] A late block parse is found

## Summary of Changes

- Matches::step reports the match it left and reached (Stepped), so a step restyles only what it touched; Matches::refound keeps the current match across a re-find.
- ReviewDiff keeps its matches as their DiffSpanHighlights, so render no longer rebuilds them; a step restyles two entries.
- ShownDoc re-highlights only the texts holding the matches a step moved between.
- Findable::recolor, driven by a QueueWindow observer on the global Theme, re-highlights found matches after a light/dark switch.
- ShownDoc records the RenderedText each text was searched in; QueueWindow observes every doc text from the moment the doc is shown and, when one's rendered text changes (a late background parse), finds again in place: the current match is kept and nothing scrolls.
- The on-screen scroll item moved to obelus-2o5h (gpui-kit has no line-visibility API); the per-frame index build left inside gpui-kit's Diff is obelus-bv0p.
