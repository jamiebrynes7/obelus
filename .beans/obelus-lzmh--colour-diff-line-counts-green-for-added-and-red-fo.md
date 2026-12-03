---
# obelus-lzmh
title: Colour diff line counts green for added and red for removed, everywhere
status: todo
type: task
priority: normal
created_at: 2026-12-03T20:55:20Z
updated_at: 2026-12-03T20:55:20Z
parent: obelus-255b
---

Reported by the user from the end-to-end demo on 2026-12-03.

A review's line counts (+N −M) are shown in plain secondary text. Added counts should be green and removed counts red, wherever the app shows them, matching the diff's own added and removed colours in both light and dark appearance (obelus-2uem).

Where they appear today:
- the sidebar row's secondary label, built as one string by `diff_stat_label` in crates/obelus-app/src/ui/session_labels.rs ("N files · +a −d"). Colouring needs styled runs or separate elements, without losing the label's accessible text or the tests that read it;
- any per-file counts in the diff file tree (crates/obelus-app/src/ui/file_tree.rs) or the diff's file headers. The headers may be drawn by gpui-kit's diff component, so check whether colouring there belongs upstream.

Take the colours from the theme, not literals, so one place defines "added" and "removed".

## Acceptance
- [ ] Added counts are green and removed counts red in the sidebar
- [ ] Every other place the app shows diff line counts uses the same colours
- [ ] Both appearances checked with UI scenarios (light and dark)
