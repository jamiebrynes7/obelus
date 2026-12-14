---
# obelus-1t5e
title: A decided diff opens scrolled 8.5px when unplaced comments shrink it
status: completed
type: bug
priority: normal
created_at: 2026-12-04T19:47:46Z
updated_at: 2026-12-05T12:07:11Z
---

Spawned by obelus-m442.

Repro: tests/done_view.rs `a_decided_diff_shows_its_annotations_inline_and_read_only`. The three unplaced comments shrink the diff viewport to 354px, so the diff overflows. It opens with the list scrolled about 8.5px: the inline `Collapse src/socket.rs` button sits at y=281, above the diff document's top at 285. gpui-kit 0.11 does the same, so this predates the bump. Under 0.12 the scroll also pins socket.rs's header over the clipped inline one, so the header is drawn twice. A diff that fits its viewport (the `decided-review-session-with-unshown-comments` scenario) is not scrolled.

## Todo
- [x] Find what scrolls the list (initial layout before the unplaced panel appears? anchor restoration?)
- [x] Open the decided diff at its top, covered by a test that checks the header is not pinned

## Summary of Changes

- Cause: opening a decided session called gpui-kit's DiffState::set_context_lines(None) (through show_every_carried_line, on each render) on the fresh diff before its first layout. rebuild_at_anchor resolves the top row (the first file's header) to the file's first source line, and reveal_line scrolls there, past the header, which gpui-kit 0.12 then pins. With slight overflow the list clamps to its max offset, which was the 8.5px in the repro. On main that repro was masked (the diff now nearly fits) but the logical top was still line 1, and any taller decided diff opened scrolled with its header pinned.
- Fix: ShownLines { AroundChanges, EveryCarried }, picked from the fetched session (ShownLines::of(SessionSummary)) and threaded through ParsedContent::show into ReviewDiff::new. A decided session's diff is built with DiffState::with_context_lines(None), so the per-render set_context_lines(None) is a no-op. QueueWindow::show_the_open_diff_whole_once_decided is renamed show_every_carried_line_once_decided.
- Test: done_view a_decided_diff_taller_than_its_viewport_opens_at_its_first_file_header (fails without the fix: the only header is the pinned copy). UI scenario: decided-review-session-taller-than-the-window.
- Follow-ups: obelus-ax5l (the same jump on set_files_collapsed / deciding in-app at the top), obelus-uzvb (state the decided → every-carried-line rule once).
