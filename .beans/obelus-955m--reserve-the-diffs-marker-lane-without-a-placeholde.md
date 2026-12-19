---
# obelus-955m
title: Reserve the diff's marker lane without a placeholder marker
status: todo
type: task
priority: low
created_at: 2026-12-19T23:20:16Z
updated_at: 2026-12-19T23:20:16Z
parent: obelus-zkkb
---

Spawned by obelus-059n's review.

obelus-app files a start-comment marker at a placeholder position (path "", line 0, `no_line_keeps_the_start_comment_lane` in `crates/obelus-app/src/ui/line_selection_gestures.rs`) whenever no line is hovered, only because obelus-diff reserves the marker lane while `gutter_markers` is non-empty (`crates/obelus-diff/src/lib.rs`). Since obelus-059n removed the group-hover opacity, a marker shows wherever it exists, so the placeholder's never matching a real line is the only guard against a stray visible "+".

## Acceptance criteria

- [ ] obelus-diff reserves the marker lane explicitly, not by inferring it from a non-empty marker list
- [ ] `LineSelectionGestures::hovered_line()` returns `Option<DiffLinePosition>` and no placeholder marker is filed
- [ ] The lane keeps its width, and the code does not shift, when the first line is hovered (`the_code_stays_put_when_the_first_line_is_hovered` still holds)
