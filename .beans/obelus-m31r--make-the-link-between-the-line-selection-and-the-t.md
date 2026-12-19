---
# obelus-m31r
title: Make the link between the line selection and the text selection visible in obelus-diff's types
status: todo
type: task
priority: low
created_at: 2026-12-19T15:44:09Z
updated_at: 2026-12-19T15:44:09Z
parent: obelus-zkkb
---

Spawned by obelus-r6tx's ontology review.

DiffState keeps the two selections linked by calls that no type states. `set_line_selection` and `select_user_lines` call `text_selection.set_local_selection(..)`, and the text-selection subscription in `DiffState::new` clears the line selection when gpui-kit reports a text selection. obelus-r6tx named the two concepts apart but left this relation implicit. Making the line selection own the local claim on the text handle, for example a type that sets the line selection and the local selection together, would let a reader see that the two exclude each other.

- [ ] Decide how the relation is expressed
- [ ] Apply it in crates/obelus-diff/src/state.rs
