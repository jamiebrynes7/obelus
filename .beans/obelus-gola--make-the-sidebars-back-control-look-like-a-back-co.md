---
# obelus-gola
title: Make the sidebar's Back control look like a back control
status: todo
type: task
priority: normal
created_at: 2026-12-03T20:59:18Z
updated_at: 2026-12-03T20:59:18Z
parent: obelus-255b
---

Reported by the user from the end-to-end demo on 2026-12-03, with a screenshot of the Done list's header: "‹ Back   Done".

The Back control in `done_header` (crates/obelus-app/src/ui/sidebar.rs) reads as odd. It is an `xsmall` ghost button labelled with a typed "‹" character and the word "Back". It is smaller and lighter than the "Done" title beside it, so it reads as a second, mismatched heading rather than a control. The chevron is a text glyph, not an icon, and doesn't line up with the label.

Make it a proper back affordance: a chevron icon from gpui-kit's icon set, sized and aligned with the title, either on its own with an accessible name and tooltip ("Back to queue") or with a label that names where it goes. Use the same control for the back action in the diff's file tree header (from obelus-vmg6), so the app has one back affordance. Confirm the look with the user on before and after renders.

## Acceptance
- [ ] The Done header's back control uses a chevron icon, aligned with the title, not a typed character
- [ ] It keeps an accessible name, and the existing tests that click it still find it
- [ ] The file tree header's back action uses the same control
- [ ] Before and after renders in light and dark, accepted by the user
