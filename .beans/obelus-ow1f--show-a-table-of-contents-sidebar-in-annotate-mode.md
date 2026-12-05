---
# obelus-ow1f
title: Show a table of contents sidebar in annotate mode
status: completed
type: task
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T16:24:51Z
parent: obelus-i85v
---

Annotate mode should have a table of contents in a sidebar built from the document's headings, playing the role the file tree plays in diff mode: it shows the document's structure and clicking an entry scrolls to it.

## Summary of Changes

A Contents column (ui/table_of_contents.rs) lists the document's headings, indented by depth. Clicking an entry scrolls its heading to the top. The file tree's hideable, resizable column was extracted into Navigator (ui/navigator.rs; FileTreeColumn/FileTreeWidth became NavigatorColumn/NavigatorWidth). The table of contents and the file tree share one hidden/width state, as the reviewer chose.
