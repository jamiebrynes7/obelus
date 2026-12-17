---
# obelus-r6tx
title: Give line selection and text selection distinct names in obelus-diff
status: todo
type: task
priority: low
created_at: 2026-12-17T23:10:41Z
updated_at: 2026-12-17T23:10:41Z
parent: obelus-zkkb
---

Spawned by obelus-29ft's ontology review.

In obelus-diff, "selected"/"selection" names two different things:
- the line selection: `SelectedLines`, `selected_lines` / `set_selected_lines`, `selected_span`, `CodePresentation::is_selected`, `LineLook.selected`, `SelectedLook`, the `begin_/drag_/end_line_selection` gestures and `DiffEvent::SelectionEnded`;
- the ordinary text selection: `CodePresentation.selection` / `DiffState::selection`, `selection_in_line`, `selected_source_range`.

`set_selected_lines` also flips the text handle (`selection.set_local_selection`), so the two are linked by a call that nothing in the types states. Since obelus-29ft they are drawn differently: line selection as a row fill and edge, text selection as a background behind the text. That makes it easier to change the wrong one.

Pick one word for each concept across obelus-diff and obelus-app (including `DiffState`'s public API used in `crates/obelus-app/src/ui/selection_gestures.rs`). Don't use "pick", which obelus-app already uses for the gesture and for verdicts.

- [ ] Choose the two words
- [ ] Rename across obelus-diff and obelus-app
