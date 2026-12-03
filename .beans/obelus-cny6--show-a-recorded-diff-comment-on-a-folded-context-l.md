---
# obelus-cny6
title: Show a recorded diff comment on a folded context line
status: todo
type: bug
created_at: 2026-12-03T12:20:47Z
updated_at: 2026-12-03T12:20:47Z
---

Spawned by obelus-azsp.

`DiffState::has_line` counts folded lines as carried, and `ReviewDiff` keeps gpui-kit's default `context_lines: Some(3)`. For a patch made with more context (e.g. `git diff -U10`), context lines inside a hunk start out folded. A recorded comment there is placed inline, but `Diff` renders line annotations only on code rows, so it stays hidden until someone expands the fold, with no hint that it is there. A reviewer can only draft such a comment after expanding the fold, so the decided view loses it again.

Options: expand the folds that hold recorded anchors when the decided view opens (gpui-kit has no public expand-only call; `scroll_to_line` also scrolls), turn folding off for decided reviews (`with_context_lines(None)`), or route folded anchors to the unplaced strip (needs a public is-rendered query).

## Todo

- [ ] Choose an approach with the user
- [ ] Make a recorded comment on a folded line visible in the decided view
- [ ] Test with a patch that has more than three context lines
