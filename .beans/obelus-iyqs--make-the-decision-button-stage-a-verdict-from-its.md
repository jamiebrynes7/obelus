---
# obelus-iyqs
title: Make the decision button stage a verdict from its menu, and colour it by verdict
status: todo
type: task
priority: normal
created_at: 2026-12-03T20:56:33Z
updated_at: 2026-12-03T20:56:33Z
parent: obelus-255b
---

Reported by the user from the end-to-end demo on 2026-12-03, with a screenshot of the header's Approve split button.

Three changes to the decision split button (`verdict_menu` in crates/obelus-app/src/ui/session_header.rs, a gpui-kit `DropdownButton`):

1. **Size and padding.** The button looks too small, with padding and alignment off next to the header's other controls. It is built `.small()`. Make it the size and alignment of the rest of the header.
2. **Colour by verdict.** Approve is a green button and Request changes a red one. Dismiss stays neutral. Take the colours from the theme, so they work in light and dark (obelus-2uem) and match the green and red used for diff counts (obelus-lzmh).
3. **Stage, don't fire.** Choosing a verdict from the menu does not decide. It puts that verdict on the main button (label and colour), and only pressing the main button decides. The button starts on Approve for each session.

Update the spec's header paragraph (docs/specs/2026-11-28-obelus.md, the Header bullet under the UI section). It says Approve is split with a menu holding Request changes and Dismiss, and does not say the menu stages. Existing behaviour should survive unchanged: unsaved annotations still block a decision and scroll into view, and the button stays locked while a verdict is sending (see obelus-n6gh).

If gpui-kit's `DropdownButton` can't take a per-verdict colour or keep a staged label, say so in the bean, and decide with the user whether to fix it upstream or build the control here.

## Acceptance
- [ ] The decision button is the size and alignment of the header's other controls
- [ ] Approve shows green and Request changes shows red, in light and dark
- [ ] Picking a verdict from the menu stages it on the main button without deciding
- [ ] Pressing the main button decides with the staged verdict
- [ ] The spec describes the staging
- [ ] Tests cover staging then deciding, and that picking from the menu alone sends nothing
