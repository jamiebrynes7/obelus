---
# obelus-azsp
title: Show a recorded diff comment whose lines fall outside every hunk
status: todo
type: task
created_at: 2026-12-02T11:27:11Z
updated_at: 2026-12-02T11:27:11Z
parent: obelus-255b
---

Spawned by obelus-4jez.

A decided review shows its recorded annotations inline via `LineAnchor::of_recorded`, which matches only file path and side. An annotation on a file the diff shows but on lines outside every hunk is handed to `Diff` as a `DiffAnnotation::line` at a position the diff never renders, so the comment silently disappears. The app's own anchors always land in a hunk, but `decide` is a protocol request any client can send.

gpui-kit keeps its line lookups (`DiffFile::line_index`, `lines`) crate-private, so the app cannot tell today whether a line is shown.

## Todo

- [ ] Find a public way to ask whether a DiffFile shows a line on a side (gpui-kit API or parsing the hunks ourselves)
- [ ] Route such annotations to the unplaced strip in `recorded_diff` and relabel it to cover both cases
- [ ] Test with a recorded annotation on lines outside the hunks
