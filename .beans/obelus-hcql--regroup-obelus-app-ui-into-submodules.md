---
# obelus-hcql
title: Regroup obelus-app ui/ into submodules
status: todo
type: task
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:19:57Z
parent: obelus-04d3
blocked_by:
    - obelus-zxxn
---

Audit §2 and Part 2 ("obelus-app `ui/`: proposed tree"), Part 3 step 6. Regroup the rest of obelus-app's flat `ui/` (55 sibling modules today) into submodules. Do it after the obelus-core moves, so only views remain. Pure moves.

## Scope

- **Groups**, following the audit's presentation-only tree:
  - `sidebar/`
  - `case_header/`: today's `session_header` + verdict + recorded ruling
  - `ruling/`: draft views, annotation card, finished annotation, `draft_editors`
  - `review/`: diff, file-change colours, review description, review panes, `line_selection/` gestures, `file_tree/` view and filter
  - `doc/`: shown doc + doc rows, `view.rs` (was `ui::markdown`), table of contents, annotations column, drawn image, and `image/` (lightbox `state` / `view` / `placement`, regions, `geometry.rs`)
  - `find/`: the find bar
  - `content_pane/`: `ui::content` + `shown_content`
  - `widgets.rs`
- **Name collisions:**
  - `ui::content` → `content_pane`, which ends the clash with `crate::content`.
  - `ui::markdown` → `doc/view.rs`, since it renders the document view, not markdown.
- **Tiny files fold into their group:** `line_ending.rs`, `step_direction.rs`, `doc_rows.rs`, `notice.rs`, `column.rs`, `test_support/session_title.rs`.
- **Image geometry**, today split across `lightbox.rs:350-619`, `image_regions.rs:79-89` and `image_zoom.rs`, goes into one `image/geometry.rs` or a `FittedImage` type.
- **Test-only code leaves production files:** `review_panes.rs:79-94` `renders`, `line_counts.rs:46`, `diff.rs:167`.
- **Parameter-bag structs** (`SidebarSessions`, `ContentSessions`, `RowParts`, `BlockView`, `TableView`, `CardPlacement`) and the `markdown.rs:270` tuple: replace them with real types where a group makes one obvious.

## Acceptance criteria

- [ ] `ui/` has no more than about 10 direct children.
- [ ] No module name collides with a top-level or obelus-core module.
- [ ] The listed tiny files are folded in.
- [ ] Image geometry lives in one place.
- [ ] No `#[cfg(test)]` helper remains in a production view file.
- [ ] Validation passes, and UI scenarios render unchanged.
