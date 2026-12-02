---
# obelus-pnta
title: As a reviewer, I want an obvious way to pick lines to comment on
status: completed
type: feature
priority: normal
created_at: 2026-12-02T11:51:40Z
updated_at: 2026-12-02T16:10:48Z
parent: obelus-255b
---

Raised in the end-to-end review of session ob-as7ec3 on 2026-12-02 (review of #47-#49).

Choosing the lines to comment on is not discoverable. Follow GitHub's diff: a visible affordance in the gutter on hover to start a comment on one line, and drag from it to extend over a range.

## Acceptance
- [x] Hovering a diff line shows a clear start-comment affordance
- [x] Dragging from it selects a line range, with the selection visibly highlighted

## Summary of Changes

- Hovering a line in an editable review diff shows a "+" in a gutter column beside its line number (a gpui-kit gutter marker, visible through `group_hover`). The +/- change symbols are gone from every review diff; colour alone shows what changed.
- Pressing the "+" starts a line selection; moving over other lines extends it (`on_line_hover` + `DiffState::set_selected_lines`), highlighted as a selection; releasing opens the comment box via the existing `annotate_selection`. Shift-press extends the current selection; moving onto the other side or another file restarts there; a press whose release is lost is abandoned on the next move without the button held.
- `MarkerSelection` (ui/marker_selection.rs) holds the marker line and the gesture's origin. A placeholder marker keeps gpui-kit's marker lane reserved, so the code never shifts on first hover or when a draft stops being editable.
- Spec updated; UI scenarios `diff-line-hovered` and `diff-lines-being-picked` added; integration tests for hover, drag down/up, click, shift-extend, lost release and layout stability.
- Follow-ups: obelus-c1dh (one owner for both selection gestures), obelus-wu1g (keyboard access for the button), obelus-zo6e (one line-number column in unified view).
