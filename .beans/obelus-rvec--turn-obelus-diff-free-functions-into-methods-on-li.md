---
# obelus-rvec
title: Turn obelus-diff free functions into methods on LineId, ContentKey, CodePresentation and friends
status: todo
type: task
created_at: 2026-12-20T10:19:56Z
updated_at: 2026-12-20T10:19:56Z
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

- [ ] No fn in obelus-diff takes a `(file, side, ix)` triple; there is one `position`; no `#[allow(..)]` remains.
- [ ] `ContentKey` exists, and `encode_key` / `decode_key` are gone.
- [ ] The render fns are `CodePresentation` methods.
- [ ] `change_color.rs` and obelus-app's `change_colors.rs` are deleted.
- [ ] obelus-app builds single-line ranges with `DiffLineRange::single`.
- [ ] Validation passes, and the diff scenarios render unchanged.
