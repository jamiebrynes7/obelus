---
# obelus-gola
title: Make the sidebar's Back control look like a back control
status: completed
type: task
priority: normal
created_at: 2026-12-03T20:59:18Z
updated_at: 2026-12-04T21:33:36Z
parent: obelus-255b
---

Reported by the user from the end-to-end demo on 2026-12-03, with a screenshot of the Done list's header: "‹ Back   Done".

The Back control in `done_header` (crates/obelus-app/src/ui/sidebar.rs) reads as odd. It is an `xsmall` ghost button labelled with a typed "‹" character and the word "Back". It is smaller and lighter than the "Done" title beside it, so it reads as a second, mismatched heading rather than a control. The chevron is a text glyph, not an icon, and doesn't line up with the label.

Make it a proper back affordance: a chevron icon from gpui-kit's icon set, sized and aligned with the title, either on its own with an accessible name and tooltip ("Back to pending sessions", matching `SidebarView::Pending` and the spec) or with a label that names where it goes. Confirm the look with the user on before and after renders.

## Acceptance
- [x] The Done header's back control uses a chevron icon, aligned with the title, not a typed character
- [x] It keeps an accessible name, and the existing tests that click it still find it
- [x] Before and after renders in light and dark, accepted by the user

## Summary of Changes

The Done header's back control is now a small ghost icon button with gpui-kit's ChevronLeft, in place of the typed "‹ Back" label. This matches the sidebar and file-tree toggles. Its tooltip and accessible name are "Back to pending sessions". That names the destination the way `SidebarView::Pending` and the spec do; "queue" in the code means the whole collection. The id `back-to-pending` is unchanged, and done_view's back helper now asserts the label. ChevronLeft joins the bundled-icon test.

The file-tree item was dropped on the user's call: that header has a hide toggle, not a back action.
