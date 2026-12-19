---
# obelus-m31r
title: Make the link between the line selection and the text selection visible in obelus-diff's types
status: completed
type: task
priority: low
created_at: 2026-12-19T15:44:09Z
updated_at: 2026-12-19T16:16:01Z
parent: obelus-zkkb
---

Spawned by obelus-r6tx's ontology review.

DiffState keeps the two selections linked by calls that no type states. `set_line_selection` and `select_user_lines` call `text_selection.set_local_selection(..)`, and the text-selection subscription in `DiffState::new` clears the line selection when gpui-kit reports a text selection. obelus-r6tx named the two concepts apart but left this relation implicit. Making the line selection own the local claim on the text handle, for example a type that sets the line selection and the local selection together, would let a reader see that the two exclude each other.

- [x] Decide how the relation is expressed
- [x] Apply it in crates/obelus-diff/src/state.rs

## Summary of Changes

Done on obelus-r6tx's branch, as the user asked in its code review.

`LineSelectionState` (crates/obelus-diff/src/line_selection.rs) now holds the line selection's range, anchor and cursor, and the claim on the text-selection handle. It is built with `LineSelectionState::claiming(handle)`. Selecting lines takes the claim (`select`, `replace`). `follow_text_selection` drops the line selection when gpui-kit selects or clears text while the claim is not held: a new text selection drops the range, anchor and cursor, and a clear drops only the range, keeping the anchor to extend from, as before. `TextSelectionActivity` maps gpui-kit's events so every case is unit-tested. `range_between` moved with it. Behaviour is unchanged.

LineSelectionState is now the only obelus code that writes the claim. `user_line_selection_extends_on_one_side` no longer flips the flag directly, and the unit tests stand in for gpui-kit through a named helper.
