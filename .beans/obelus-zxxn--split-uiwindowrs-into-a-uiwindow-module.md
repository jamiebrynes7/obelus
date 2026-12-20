---
# obelus-zxxn
title: Split ui/window.rs into a ui/window/ module
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:20:13Z
parent: obelus-04d3
blocked_by:
    - obelus-wbsz
---

Audit §4 (`ui/window.rs`), Part 3 step 6. Restructure `ui/window.rs` (2912 lines; `QueueWindow`, by then `DocketWindow`, has 22 fields and 81 methods) into a `ui/window/` module. Do it after the domain state has moved to obelus-core. Pure moves first, then behaviour-preserving refactors.

## Scope

- **`ui/window/`:**
  - `mod.rs`: struct, `new`, `Render`
  - `case.rs`: fetch and settle
  - `lightbox.rs`: replaces the 14 forwarding methods with direct use where possible
  - `annotations.rs`, `find.rs`
  - `layout.rs`, with `title_bar`
  - `read_countdown.rs`: wiring only
  - `tests/`, split by concern (today 1640 lines in one block)
- **Accessors:**
  - `OpenSession::shown()` / `shown_mut()` replace the 8 copies of the `match &self.open_session { OpenSession::Showing { content, .. } => …, _ => None }` accessor.
  - Group the layout fields into `WindowLayout`. Fold in obelus-ndtu's single sidebar-state value.
- **State changes leave `render()`** (`:1141-1182`): draft creation, lazy pane building, gesture subscription and file-tree relabelling.
- **Context type:** move `QUEUE_WINDOW_CONTEXT` to a keys module, so `find_bar.rs` and `lightbox.rs` stop importing from the window.
- **Leaner `Context`:** methods that need only `&mut App` stop taking `Context<DocketWindow>`; 18 `ui/` files take it today.
- **Possibly needless clones:** `window.rs:894/951` call `.clone().update(..)` on an `Entity`.

## Acceptance criteria

- [ ] `ui/window.rs` is gone; no file under `ui/window/` exceeds roughly 600 lines, tests excepted.
- [ ] One `shown()` / `shown_mut()` accessor replaces the 8 copies.
- [ ] `render()` does not mutate window state.
- [ ] The window context lives in a keys module.
- [ ] obelus-ndtu is completed by this change, or annotated.
- [ ] Validation passes, and UI scenarios render unchanged.


## Related beans

obelus-ndtu (sidebar state value).
