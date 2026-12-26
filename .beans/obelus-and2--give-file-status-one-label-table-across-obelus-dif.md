---
# obelus-and2
title: Give file status one label table across obelus-diff and obelus-app
status: todo
type: task
created_at: 2026-12-26T18:05:34Z
updated_at: 2026-12-26T18:05:34Z
parent: obelus-04d3
---

Found by the ontological review of obelus-rvec. True on main before that change.

`DiffFileStatus::label` in obelus-diff ("Added file", "Deleted file", ...) and `FileChange::accessible_name_of` in obelus-app (", added", ...) each label the same file status. `FileChange` also mirrors `DiffFileStatus` one-for-one, with its own `_ => None` arm (`crates/obelus-app/src/ui/file_change.rs`).

## Todo

- [ ] Decide whether `FileChange` should exist apart from `DiffFileStatus`, or be derived from it
- [ ] Give each status's wording a single home
