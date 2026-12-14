---
# obelus-cny6
title: Show a recorded diff comment on a folded context line
status: completed
type: bug
priority: normal
created_at: 2026-12-03T12:20:47Z
updated_at: 2026-12-03T20:42:45Z
---

Spawned by obelus-azsp.

`DiffState::has_line` counts folded lines as carried, and `ReviewDiff` keeps gpui-kit's default `context_lines: Some(3)`. For a patch made with more context (e.g. `git diff -U10`), context lines inside a hunk start out folded. A recorded comment there is placed inline, but `Diff` renders line annotations only on code rows, so it stays hidden until someone expands the fold, with no hint that it is there. A reviewer can only draft such a comment after expanding the fold, so the decided view loses it again.

Options: expand the folds that hold recorded anchors when the decided view opens (gpui-kit has no public expand-only call; `scroll_to_line` also scrolls), turn folding off for decided reviews (`with_context_lines(None)`), or route folded anchors to the unplaced strip (needs a public is-rendered query).

## Todo

- [x] Choose an approach with the user
- [x] Make a recorded comment on a folded line visible in the decided view
- [x] Test with a patch that has more than three context lines

## Decision

Chosen with the user: a decided review shows every line its patch carries, with no folds (`set_context_lines(None)`).

## Summary of Changes

A decided review now shows every line its patch carries: on each render, `QueueWindow::show_the_open_diff_whole_once_decided` calls the new `ReviewDiff::show_every_carried_line` (`set_context_lines(None)`) when the open decision is `Decided`. A recorded comment on context that three lines of context would fold therefore sits inline under its line. A pending diff still folds. `open_decision` is now one helper, so a single place decides between drafting and decided, and it no longer indexes `decision_drafts` in a way that could panic. A new `wide-context.patch` fixture (10 lines of context) backs a done_view test for the decided case, a review_diff test that pending diffs still fold, and the `decided-review-session-with-comment-on-folded-context` UI scenario.
