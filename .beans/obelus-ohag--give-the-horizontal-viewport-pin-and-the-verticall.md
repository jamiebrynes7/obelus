---
# obelus-ohag
title: Give the horizontal viewport pin and the vertically pinned file different names
status: todo
type: task
created_at: 2026-12-18T10:06:15Z
updated_at: 2026-12-18T10:06:15Z
parent: obelus-255b
---

From the ontology review of obelus-m69u. In obelus-diff, "pin" names two concepts:

- ViewportPin / pinned_to_viewport (crates/obelus-diff/src/lib.rs): a header or card held to the viewport against horizontal scroll.
- DiffState::last_pin and pin_placed_anew (crates/obelus-diff/src/state.rs): the file whose header sticks to the top under vertical scroll, and its slide.

Pick one word for each so a reader can tell them apart.

## Todo

- [ ] Rename one of the two concepts across obelus-diff
