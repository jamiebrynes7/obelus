---
# obelus-azsp
title: Show a recorded diff comment whose lines fall outside every hunk
status: completed
type: task
priority: normal
created_at: 2026-12-02T11:27:11Z
updated_at: 2026-12-03T12:20:52Z
parent: obelus-255b
---

Spawned by obelus-4jez.

A decided review shows its recorded annotations inline via `LineAnchor::of_recorded`, which matches only file path and side. An annotation on a file the diff shows but on lines outside every hunk is handed to `Diff` as a `DiffAnnotation::line` at a position the diff never renders, so the comment silently disappears. The app's own anchors always land in a hunk, but `decide` is a protocol request any client can send.

gpui-kit keeps its line lookups (`DiffFile::line_index`, `lines`) crate-private, so the app cannot tell today whether a line is shown.

## Todo

- [x] Find a public way to ask whether a DiffFile shows a line on a side (gpui-kit API or parsing the hunks ourselves)
- [x] Route such annotations to the unplaced strip in `recorded_diff` and relabel it to cover both cases
- [x] Test with a recorded annotation on lines outside the hunks

## Summary of Changes

No hunk parsing was needed: gpui-kit's `DiffState::has_line` is public, and `ReviewDiff::carries_every_line_of` already wraps it for drag selection. `recorded_diff` now places a recorded anchor inline only if the diff carries every line of its range (new `LineAnchor::diff_range`). Anything else goes to the unplaced strip, now labelled "Comments on lines this diff does not show". `tests/done_view.rs` covers a range wholly past the hunk and one that runs off the hunk's end. A new UI scenario, `decided-review-session-with-unshown-comments`, shows the strip.

Follow-ups: obelus-efg3 (make `of_recorded` refuse uncarried lines itself) and obelus-cny6 (a recorded comment on a folded context line stays hidden).
