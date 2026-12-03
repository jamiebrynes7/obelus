---
# obelus-j6sv
title: Let the diff's file tree show names wider than its column
status: completed
type: bug
priority: normal
created_at: 2026-12-03T20:54:53Z
updated_at: 2026-12-03T21:44:56Z
parent: obelus-255b
---

Reported by the user from the end-to-end demo on 2026-12-03.

The file tree beside an open diff (from obelus-vmg6, crates/obelus-app/src/ui/file_tree.rs) cuts off file and folder names that are wider than its column. It does not scroll sideways, so a deeply nested or long name can't be read without dragging the column wider, and the column stops at 480px.

Decide how an overflowing name is shown. Options:
- scroll the tree horizontally;
- keep truncation but make it readable, e.g. an ellipsis in the middle so the file name stays visible, with the full path on hover.

The column width interacts with obelus-oxam (what gives way when the window is narrow) and obelus-epdr (one resizable side-column concept), so check both before choosing.

## Acceptance
- [x] A file or folder name wider than the tree column can be read in full without resizing the column
- [x] A UI scenario shows the tree with an overflowing name

## Summary of Changes

Chosen with the user: keep the end ellipsis, show each row's full path in a tooltip on hover, and shrink the indent per nesting level from 12px to 8px. Horizontal scrolling was ruled out because gpui-kit's `tree()` doesn't expose horizontal sizing on its virtualized list.

- `ui/file_tree.rs`: each row's label carries a tooltip with its tree id. That is a file's full path, or a folder's path with a trailing slash. `INDENT_PER_DEPTH` is now 8px.
- Tests: hovering a file row shows `src/queue.rs`, and hovering a folder row shows `src/`.
- UI scenarios `review-file-tree-overflowing-name` and `review-file-tree-full-path-on-hover`, with a `long-names.patch` fixture and `Harness::advance_clock` to get past the tooltip delay.
- Follow-up: obelus-qtgf (what the full path means for a renamed file).
