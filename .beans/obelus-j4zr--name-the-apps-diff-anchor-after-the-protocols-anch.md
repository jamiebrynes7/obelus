---
# obelus-j4zr
title: Name the app's diff anchor after the protocol's Anchor::Diff
status: todo
type: task
created_at: 2026-12-04T21:46:09Z
updated_at: 2026-12-04T21:46:09Z
---

Spawned by obelus-ph8c (ontological review, entrenched).

`LineAnchor` (crates/obelus-app/src/ui/annotation.rs) now holds exactly a protocol `DiffLines` and only ever stands for `Anchor::Diff`, so "Line" no longer tells it apart: an `Anchor::File` is lines too. "lines" is also overloaded: `LineAnchor.lines` is a `DiffLines`, `FileLines.lines` is a `LineRange`, and code reads `lines.lines`.

- [ ] Rename `LineAnchor` (e.g. `DiffAnchor`) and its `lines` field so each name means one thing
