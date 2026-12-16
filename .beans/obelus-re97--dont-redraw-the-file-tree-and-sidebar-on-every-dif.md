---
# obelus-re97
title: Don't redraw the file tree and sidebar on every diff scroll frame
status: completed
type: task
priority: normal
created_at: 2026-12-16T15:00:37Z
updated_at: 2026-12-16T15:54:49Z
---

Scrolling a diff notifies QueueWindow (the diff renders inside it), so every scroll frame rebuilds the whole window. Profiling a 176-file review while scrolling showed the file tree's uniform_list at ~18% of real frame draw time (~29% headless); median frame 4.1ms, p90 8.1ms against 8.3ms at 120Hz, so contention tips ~2% of frames over.

Render the file tree (and sidebar if it pays) as gpui cached views so a diff scroll reuses their last frame.

- [x] File tree renders as a cached view, redrawn only when what it shows changes
- [x] Sidebar renders as a cached view if it is a measurable share of the frame (it is not: a few rows, ~0% of a frame; left uncached)
- [x] Nothing the cached views show goes stale (reviewed ticks, filter, selection, column width/visibility, theme)
- [x] Before/after scroll bench numbers recorded here
- [x] Real-app frame times (ZED_MEASUREMENTS) confirm the gain (skipped by the user's call: unit tests pin the caching and UI acceptance tests cover behaviour)

## Notes

Headless bench (ui-scenarios, 40k-line/176-file patch, main-thread CPU per draw, before/after interleaved x3, plain `window.draw` like the app):
- no scroll: ~1.72ms -> ~1.15ms (-33%)
- 60px/frame: ~1.73ms -> ~1.32ms (-24%)
- 300px/frame: ~1.90ms -> ~1.36ms (-28%)

Testing: gpui-kit's `render_frame` calls `window.refresh()`, which disables view caching, so tests draw with plain `window.draw` (as the app and TestAppContext's own post-update draw do). A `#[cfg(test)]` render counter on the file tree pane lets window.rs tests assert scrolling the diff never redraws it, and that ticking, narrowing, typing a filter, resizing and switching light/dark each do (with the new content shown). gpui itself redraws the cached pane when a model it read (TreeState, InputState) notifies; a QueueWindow notify does not, so the pane observes QueueWindow, pinned by a contract test. Mutation-checked: drawing the diff inside QueueWindow, uncaching the tree, or making the observer inert each fails a test.

## Summary of Changes

- New `ui/review_panes.rs`: per-ReviewDiff `DiffPane` (renders the diff, so a scroll notifies it rather than QueueWindow) and `FileTreePane` (a gpui cached view sized by the navigator column, observing QueueWindow; gpui redraws it when the TreeState or filter InputState it read notifies).
- `content.rs` draws the panes (hidden file column still renders inline); `window.rs` gains `shown_file_tree` / `shown_diff_body` and prepares the panes after the file filter.
- Dropped the QueueWindow-level selection-gesture redraw: the diff pane reads the gestures every frame.
- Sidebar left uncached (negligible share).
- Tests in `window.rs` draw like the app and count file-tree renders (`#[cfg(test)]`): scrolling never redraws the tree; a QueueWindow notify, ticking reviewed, narrowing, typing a filter, resizing and light/dark each do. Mutation-checked.
- Headless bench: scroll-frame CPU down ~24–33%. Reviewed and approved in obelus (ob-trx48p).
