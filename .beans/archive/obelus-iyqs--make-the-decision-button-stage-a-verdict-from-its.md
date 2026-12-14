---
# obelus-iyqs
title: Make the decision button stage a verdict from its menu, and colour it by verdict
status: completed
type: task
priority: normal
created_at: 2026-12-03T20:56:33Z
updated_at: 2026-12-03T21:51:25Z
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
- [x] The decision button is the size and alignment of the header's other controls
- [x] Approve shows green and Request changes shows red, in light and dark
- [x] Picking a verdict from the menu stages it on the main button without deciding
- [x] Pressing the main button decides with the staged verdict
- [x] The spec describes the staging
- [x] Tests cover staging then deciding, and that picking from the menu alone sends nothing

## Summary of Changes

gpui-kit needed no upstream change: `DropdownButton` takes the theme button variants, and the app holds the staged label.

- `DecisionDraft` holds a `staged_verdict`, starting at Approve, so each session has its own. `stage_verdict` is refused once the draft is no longer editable. `begin_sending` takes the verdict from the draft, and `QueueWindow::decide` no longer takes one.
- The header's split button (`decide`) shows the staged verdict. Its menu lists all three verdicts with the staged one ticked, and picking one only stages it.
- Colours: `verdict_button_variant` in ui/verdict.rs maps Approve to Success, Request changes to Danger and Dismiss to Default. In light mode, app.rs overrides the theme's success and danger button fills with solid, darkened versions of the theme's own green and red, with light text, and a 1px divider in a light tint of the button's colour separates the halves. Dark mode keeps gpui-kit's tinted fills with a plain gap.
- Spacing: more padding on the label, and `gap_3` between the header controls. In headless renders the button was already the same height as the other controls, so its size is unchanged. The user accepted the result after three rounds of renders.
- The spec's Header bullet describes staging. Red marks the action; a recorded changes-requested verdict keeps its amber status colour.
- Tests: staging sends nothing and pressing the button sends the staged verdict; each session starts on Approve and keeps its own staged verdict. The existing verdict helpers in obelus-app and CLI tests now stage, then press.
- Follow-up: obelus-lycm (share the test helper; test that staging is refused while sending).
