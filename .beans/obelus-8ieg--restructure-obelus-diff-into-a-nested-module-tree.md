---
# obelus-8ieg
title: Restructure obelus-diff into a nested module tree
status: todo
type: task
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:19:57Z
parent: obelus-04d3
blocked_by:
    - obelus-rvec
    - obelus-qbeb
    - obelus-sv5d
---

Audit §2, §4 and Part 2 ("obelus-diff: proposed tree"), Part 3 step 6. Restructure obelus-diff: 33 files sit at its crate root, `lib.rs` is 1476 lines and `state.rs` 1417.

## Scope

- **Tree:**
  - `lib.rs`: mod decls, `init()`, actions; no re-exports
  - `diff.rs`: the `Diff` builder, `DiffAnnotation`, `DiffMode`
  - `model/`: `document`, `parser`, `excerpts.rs` (was the misnamed `reference_view.rs`), `line_counts`, and a `cfg(test)` fixture moved out of `document.rs:568-640`
  - `state/`: `DiffState` split into `RowProjection`, `ViewportState` and `PresentationCache`; `rows.rs`, `line_selection.rs`, `content_key.rs`
  - `render/`: `render_diff` broken up, `CodePresentation`, `header.rs`, `rows.rs`, `actions.rs`
  - `paint/`, `syntax/`, `element_ids.rs`
  - `tests/`: `support.rs` plus one module per area
- **`render_diff`:** the ~295-line fn's 13 action handlers stop repeating `if !body_focused(..) { return; }`.
- **`DiffState::new`:** split its ~110 lines of closure wiring along the three concerns.
- **One test layout:** move the 11 sibling `foo_tests.rs` modules into `tests/` or inline `mod tests`. `painted_row` has both today.
- **One relative-path form:** use `crate::` / `pub(crate)` consistently. Today 24 files use one form and 12 the other.

## Acceptance criteria

- [ ] No more than about 8 direct children under `src/`; `lib.rs` and every state or render file stays under roughly 600 lines.
- [ ] `DiffState` is composed of the three named parts.
- [ ] No `mod foo_tests;` remains, and every obelus-diff entry is deleted from `no-sibling-test-module`'s `ignores:` list.
- [ ] Validation passes, the diff scenarios render unchanged, and the scroll benchmark shows no regression.
