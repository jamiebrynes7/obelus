---
# obelus-lzmh
title: Colour diff line counts green for added and red for removed, everywhere
status: completed
type: task
priority: normal
created_at: 2026-12-03T20:55:20Z
updated_at: 2026-12-05T17:51:23Z
parent: obelus-255b
---

Reported by the user from the end-to-end demo on 2026-12-03.

A review's line counts (+N −M) are shown in plain secondary text. Added counts should be green and removed counts red, wherever the app shows them, matching the diff's own added and removed colours in both light and dark appearance (obelus-2uem).

Where they appear today:
- the sidebar row's secondary label, built as one string by `diff_stat_label` in crates/obelus-app/src/ui/session_labels.rs ("N files · +a −d"). Colouring needs styled runs or separate elements, without losing the label's accessible text or the tests that read it;
- any per-file counts in the diff file tree (crates/obelus-app/src/ui/file_tree.rs) or the diff's file headers. The headers may be drawn by gpui-kit's diff component, so check whether colouring there belongs upstream.

Take the colours from the theme, not literals, so one place defines "added" and "removed".

## Acceptance
- [x] Added counts are green and removed counts red in the sidebar
- [x] Every other place the app shows diff line counts uses the same colours
- [x] Both appearances checked with UI scenarios (light and dark)

## Summary of Changes

- New `ui/line_counts.rs`: `LineCounts` (additions/deletions, from a `DiffStat` or a `DiffFile`) and `CountedLabel`, which builds the `+N −M` text once, keeps its byte ranges, and renders a single `StyledText` with the additions run in `change_colors::added` and the deletions run in `change_colors::removed`. One text element keeps truncation and the label's whole text.
- `session_labels::kind_and_size` returns a `CountedLabel`; the sidebar's pending row renders it styled. The diff file header renders its counts through `CountedLabel::counts`. The file tree shows no counts, so these are the only two places.
- Checked in light and dark with `open-review-session` and `review-file-tree-file-changes`; the user approved them.
