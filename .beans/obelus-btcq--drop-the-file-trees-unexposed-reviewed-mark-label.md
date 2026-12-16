---
# obelus-btcq
title: Drop the file tree's unexposed Reviewed mark label and spec the reviewed announcement
status: todo
type: task
created_at: 2026-12-16T14:30:23Z
updated_at: 2026-12-16T14:30:23Z
parent: obelus-255b
---

Follow-up from obelus-l71v's ontological review (pre-existing on main).

- `reviewed_mark` in crates/obelus-app/src/ui/file_tree.rs still carries `.aria_label("Reviewed")` on an unroled div. gpui-pre never exposes it, and obelus-fkfa already folds ", reviewed" into the row label. obelus-l71v removed the matching dead label from the contents' Commented mark, so the two navigators now differ.
- docs/specs/2026-11-28-obelus.md (file tree, ~line 339) says VoiceOver announces a file row as its name and change, but omits the ", reviewed" suffix.

## Acceptance
- [ ] The reviewed mark carries no aria_label
- [ ] The spec says a reviewed file row is announced with ", reviewed"
