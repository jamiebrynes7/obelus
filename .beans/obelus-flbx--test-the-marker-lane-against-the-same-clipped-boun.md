---
# obelus-flbx
title: Test the marker lane against the same clipped bounds as the line hover
status: todo
type: task
priority: low
created_at: 2026-12-19T23:20:16Z
updated_at: 2026-12-19T23:20:16Z
parent: obelus-zkkb
---

Found in obelus-059n's concept review; just as true before it.

`CodeGeometry::is_in_marker_lane` (`crates/obelus-diff/src/code_layer.rs`) tests the unclipped `PaintedLine::marker_lane`, while `hover_at` tests the clipped `visible_row`. They agree only because the mouse-down handler also checks the CodeLayer hitbox.

## Acceptance criteria

- [ ] The marker lane a press is tested against is clipped like `visible_row`
