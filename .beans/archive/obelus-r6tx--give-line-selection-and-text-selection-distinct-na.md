---
# obelus-r6tx
title: Give line selection and text selection distinct names in obelus-diff
status: completed
type: task
priority: low
created_at: 2026-12-17T23:10:41Z
updated_at: 2026-12-19T16:16:01Z
parent: obelus-zkkb
---

Spawned by obelus-29ft's ontology review.

In obelus-diff, "selected"/"selection" names two different things:
- the line selection: `SelectedLines`, `selected_lines` / `set_selected_lines`, `selected_span`, `CodePresentation::is_selected`, `LineLook.selected`, `SelectedLook`, the `begin_/drag_/end_line_selection` gestures and `DiffEvent::SelectionEnded`;
- the ordinary text selection: `CodePresentation.selection` / `DiffState::selection`, `selection_in_line`, `selected_source_range`.

`set_selected_lines` also flips the text handle (`selection.set_local_selection`), so the two are linked by a call that nothing in the types states. Since obelus-29ft they are drawn differently: line selection as a row fill and edge, text selection as a background behind the text. That makes it easier to change the wrong one.

Pick one word for each concept across obelus-diff and obelus-app (including `DiffState`'s public API used in `crates/obelus-app/src/ui/selection_gestures.rs`). Don't use "pick", which obelus-app already uses for the gesture and for verdicts.

- [x] Choose the two words (user chose: "line selection" and "text selection", every name qualified)
- [x] Rename across obelus-diff and obelus-app

## Summary of Changes

Every name in obelus-diff and obelus-app now says which selection it means, using the words the user chose: "line selection" for whole lines chosen by line-number clicks, drags or the keyboard, and "text selection" for gpui-kit's character selection.

- DiffState public API: `line_selection` / `set_line_selection` and `DiffEvent::LineSelectionStarted/Changed/Ended`. Internals: `text_selection` (the TextSelectionHandle), `ResolvedLineSelection` / `resolved_line_selection` (was SelectedLines/selected_span), `line_selection_anchor/cursor`, `selecting_lines`, `keyboard_select_lines`, `select_all_lines`, `select_user_lines`.
- Drawing: `CodePresentation::is_line_selected`, `LineLook.line_selected`, `LineSelectionLook`. The module `selection.rs` is now `text_selection.rs` (`text_selection_source_range`, `text_selection_in_line`), and code_layer's run/chunk names say text selection. `merge_highlights` moved to its own `highlight_layers` module because it layers every highlight, not only the text selection.
- obelus-app: `LineSelectionGestures` (module `line_selection_gestures`), `LineSelectionFinished`, `keyboard_line_selection`, `COMMENT_ON_LINE_SELECTION` (element id `comment-on-line-selection`), and `LineNumberPress` with `LineSelectionEnding` (was LineNumberSelection/SelectionEnd).
- Test names and fixtures follow the same words. Behaviour is unchanged.

Spawned obelus-rep4 (spec wording) and obelus-m31r (LineSelectionState). Both were done on this branch at the user's request.
