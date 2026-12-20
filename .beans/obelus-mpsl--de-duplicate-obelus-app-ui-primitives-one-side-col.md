---
# obelus-mpsl
title: 'De-duplicate obelus-app UI primitives: one side column, icon_button, alert and placeholder'
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:20:13Z
parent: obelus-04d3
blocked_by:
    - obelus-hcql
---

Audit §5 ("Production duplication"), Part 3 step 7. De-duplicate obelus-app's UI primitives into `ui/widgets.rs` (or the component module obelus-lh1r starts).

## Scope

- **One resizable side column:**
  - `NavigatorWidth`, `CommentsWidth` (by then `AnnotationsWidth`) and `SidebarWidth`, along with the file tree's width, share identical `NARROWEST` / `WIDEST` / `clamped` / `pixels` / `Default`. They become one `ColumnWidth` holding its bounds.
  - The `{ hidden, width }` structs become one `Column`.
  - The empty drag marker types become one `EdgeDrag<T>`.
  - The clamp tests become one.
  - Keep each column's own lifetime rule (sidebar hidden resets on close, Annotations column resets on case open, file tree holds for the window) as a method or type.

  This is obelus-epdr and obelus-e1e7; complete them here.
- **`widgets::icon_button`** replaces the 13 hand-built `.small().ghost().icon(..).tooltip(x).accessibility_label(x)` chains.
- **Alert and placeholder widgets:** "alert headline + muted reason" (4 copies: `ui/status.rs:16`, `content.rs:220`, `session_header.rs:235`, `diff.rs:679`) and the muted placeholder (5 copies).
- **Small repeats:** `trim().is_empty()` (6 times in `ui/`) and the duplicated tree walk (`file_tree_items.rs:78` / `file_tree_source.rs:100`).
- **Related:** obelus-lh1r (shared component layer, under the visual-system epic) covers the broader inventory. If it has landed, put these widgets in its module; if not, `widgets.rs` becomes its starting point. Leave a note on obelus-lh1r either way.

## Acceptance criteria

- [ ] One `ColumnWidth` / `Column` / `EdgeDrag<T>` serves every resizable column, with one clamp test, and the lifetime rules are stated in code or tests.
- [ ] Every ghost icon button is built with `icon_button`.
- [ ] The alert and placeholder each have one widget.
- [ ] obelus-epdr and obelus-e1e7 are completed; obelus-lh1r is annotated.
- [ ] Validation passes, and before/after UI scenarios show no visual change.


## Related beans

obelus-epdr, obelus-e1e7, obelus-lh1r.
