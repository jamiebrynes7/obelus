---
# obelus-lh1r
title: Start a shared component layer for obelus-app views
status: todo
type: task
priority: normal
created_at: 2026-12-11T16:27:34Z
updated_at: 2026-12-20T10:20:32Z
parent: obelus-g0or
blocked_by:
    - obelus-vfsy
    - obelus-iotm
---

## What to build

A shared component layer for obelus-app: one module of small, reusable UI components that feature views compose instead of styling raw divs. Every component takes its colours from palette roles and its sizes from the type scale, so a view never picks a colour, text size or radius itself.

`crates/obelus-app/src/ui/` is flat today, and a few modules are already components in all but name: `column.rs` (column header), `notice.rs`, `line_counts.rs`, `change_colors.rs`, and the change dots in the file tree. Start with an inventory of styling repeated across views (headers, rows, badges, counts, dots, toggles, icon buttons, empty states), then:

- Move the existing component-like pieces into the component module.
- Add the first new members:
  - **Tag:** XS text in a 3px-radius bordered box, for short labels such as a repo name or a session kind.
  - **Status dot:** a 6–7px filled circle in a palette role, for state at a glance (e.g. a file's change kind in the tree).
  - **Section heading:** XS muted small-caps text for labelling groups in panels.
- Replace the ad hoc versions in feature views with the components.

Only extract what is repeated or clearly reusable now. Anything the inventory finds but this ticket doesn't extract becomes a follow-up bean.

## Acceptance criteria

- [ ] obelus-app has one component module; the existing component-like pieces (column header, notice, line counts, change colours/dots) live there.
- [ ] Tag, status dot and section heading exist there, and every place obelus-app shows those ideas uses them.
- [ ] Components take colours only from palette roles and sizes only from the type scale; no hex literal or raw pixel text size sits in a component.
- [ ] The inventory's leftover candidates are filed as follow-up beans.
- [ ] Before/after renders of the queue, a review and a document session in light and dark show no unintended visual change beyond the new pieces.


## Update (2026-12-20)

obelus-mpsl (epic obelus-04d3) extracts `icon_button`, alert and placeholder widgets and one side-column shape into `ui/widgets.rs`. obelus-hcql regroups `ui/` and folds `column.rs` / `notice.rs` / `change_colors.rs`. Whichever lands first sets the module; the other adapts.
