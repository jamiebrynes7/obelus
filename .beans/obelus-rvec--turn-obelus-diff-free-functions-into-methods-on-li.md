---
# obelus-rvec
title: Turn obelus-diff free functions into methods on LineId, ContentKey, CodePresentation and friends
status: completed
type: task
priority: normal
created_at: 2026-12-20T10:19:56Z
updated_at: 2026-12-26T18:08:51Z
parent: obelus-04d3
---

Audit §1b, §1c and §7, Part 3 step 4, for obelus-diff. Free functions become methods on the types they take, and types that already exist get used.

## Scope

- **`LineId { file, side, ix }` (`painted_row.rs:38`) everywhere** a `(file, side, ix)` triple is threaded today (14 fns). Collapse `LineId::position`, `DiffState::position` and `CodePresentation::position` into one. This removes both `#[allow(clippy::too_many_arguments)]` (`lib.rs:1027/1351`).
- **A `ContentKey` type** replaces the bare `u64` from `encode_key` / `decode_key` (`state.rs:1252/1261`). The snapshot decode duplicated in `state.rs:197` and `text_selection.rs:50` happens once.
- **`impl CodePresentation`** for the roughly 10 render fns that take `code: &CodePresentation` (`lib.rs:857-1409`).
- **`DiffSide::change_color()`.** Delete `change_color.rs` and obelus-app's `ui/change_colors.rs` wrapper.
- **Small fns become methods:**
  - `side_label` → `DiffSide::label`
  - `status_label` → `DiffFileStatus::label`
  - `range_between` → `DiffLineRange::between`
  - `append_line_counts` → `LineCountRuns::append`
  - `press` → `CodeGeometry::press`
- **`DiffLineRange::single`, `start_position` and `end_position`,** used by the 5 open-coded sites in obelus-app (`start_comment_drag.rs:34`, `line_selection_gestures.rs:108/205`, `diff.rs:248/258`).
- **Small items:**
  - `has_line_ending_change`'s slice is written 3 times; write it once. Same for the run-scanning `while` loop, written 4 times in `state.rs`.
  - `state.rs:1142` `let _ = self.list.clone().with_uniform_item_height(h)`: fix or delete.
  - `format!(..).to_string()` appears 6 times.
  - Name the tint opacities.
  - `LayoutKey::new`'s positional `Pixels` arguments get names.
  - Re-check the crate-wide `#![expect(.., reason = "kept as copied from gpui-kit")]` and narrow or drop it.

## Acceptance criteria

- [x] No fn in obelus-diff takes a `(file, side, ix)` triple; there is one `position`; no `#[allow(..)]` remains.
- [x] `ContentKey` exists, and `encode_key` / `decode_key` are gone.
- [x] The render fns are `CodePresentation` methods.
- [x] `change_color.rs` and obelus-app's `change_colors.rs` are deleted.
- [x] obelus-app builds single-line ranges with `DiffLineRange::single`.
- [x] Validation passes, and the diff scenarios render unchanged.

## Summary of Changes

- `LineId` moved to `document.rs` and replaces every `(file, side, ix)` triple; `LineId::position` is the one position (the `DiffState` and `CodePresentation` copies and `DiffState::line_position` are gone), and `LineId::representing` decides which line stands for a pair. Both `too_many_arguments` expects are gone.
- `ContentKey` (text_selection.rs) replaces `encode_key`/`decode_key`, with `From` both ways against `TextSelectionContentKey` and `document_order` for text-selection runs. `OwnedEnds` decodes the snapshot once; `SourceSelection` replaces `text_selection_source_range`/`text_selection_in_line`.
- The render fns are `CodePresentation` methods; `CodePresentation` carries `strip_width`, and `LineLook` carries its text as a `LineId`.
- `DiffSide::change_color`/`label`, `DiffFileStatus::label`, `DiffLineRange::single`/`between` (with `start_position`/`end_position` made public), `LineCountRuns::append`/`highlights`, `DiffFile::line_ending`/`has_line_ending_change`, `CodeGeometry::press`. `change_color.rs` and obelus-app's `change_colors.rs` are deleted.
- obelus-app builds single-line ranges with `DiffLineRange::single` and reads range ends with `start_position`/`end_position`.
- `run_end` replaces the four run-scanning loops; `visible_pairs` reuses `hunk_ends`. The `let _` on `with_uniform_item_height` is gone, along with `format!(..).to_string()`. Tint opacities are named in `tint`, and `LayoutKey` is built with named fields.
- The crate-wide `#![expect]` is gone: `type_complexity` is fixed with `SpansPerLine`, the production one-range `Vec`s became iterators, and two test sites carry a local `single_range_in_vec_init` expect.
- docs/code-style.md now says obelus-diff's document types may carry their own colours and labels (user decision).
- The 16 diff UI scenarios render byte-identical before and after.
