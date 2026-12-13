---
# obelus-lpt7
title: Decide whether a cross-side recorded comment should place in split view
status: todo
type: task
priority: low
created_at: 2026-12-13T16:48:03Z
updated_at: 2026-12-13T16:48:03Z
---

Spawned by obelus-efg3 (ontological review, pre-existing).

Whether a diff selection can be anchored is decided in two places. The cross-side check (unified view only) lives in `ReviewDiff::anchor_of` (crates/obelus-app/src/ui/diff.rs). The every-line-carried check lives in `LineAnchor::on` (annotation.rs). `recorded_diff` applies only the carried check, so an OldAndNew recorded annotation places inline in split view, even though the same range cannot be created there.

- [ ] Decide whether this asymmetry is intended (placing vs creating), and either state it in a test name or route placement through the same cross-side rule
