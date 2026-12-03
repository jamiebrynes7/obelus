---
# obelus-j6sv
title: Let the diff's file tree show names wider than its column
status: todo
type: bug
priority: normal
created_at: 2026-12-03T20:54:53Z
updated_at: 2026-12-03T20:54:53Z
parent: obelus-255b
---

Reported by the user from the end-to-end demo on 2026-12-03.

The file tree beside an open diff (from obelus-vmg6, crates/obelus-app/src/ui/file_tree.rs) cuts off file and folder names that are wider than its column. It does not scroll sideways, so a deeply nested or long name can't be read without dragging the column wider, and the column stops at 480px.

Decide how an overflowing name is shown. Options:
- scroll the tree horizontally;
- keep truncation but make it readable, e.g. an ellipsis in the middle so the file name stays visible, with the full path on hover.

The column width interacts with obelus-oxam (what gives way when the window is narrow) and obelus-epdr (one resizable side-column concept), so check both before choosing.

## Acceptance
- [ ] A file or folder name wider than the tree column can be read in full without resizing the column
- [ ] A UI scenario shows the tree with an overflowing name
