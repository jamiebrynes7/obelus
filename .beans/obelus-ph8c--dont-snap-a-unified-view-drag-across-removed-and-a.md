---
# obelus-ph8c
title: Don't snap a unified-view drag across removed and added lines to the added side
status: todo
type: bug
priority: normal
created_at: 2026-12-03T20:53:20Z
updated_at: 2026-12-03T20:53:20Z
---

Reported by the user from the end-to-end demo on 2026-12-03.

In the unified diff, a line-number drag that starts on a removed line and continues over the matching added lines makes the highlight jump to the added line. The selection loses everything the reviewer dragged over on the removed side, and nothing says why.

Cause: a diff line selection must stay on one side. When a drag crosses sides, the selection restarts at the line the drag reached (see obelus-tgsm and obelus-c52b, which give that rule one owner). In split view the sides are separate columns, so this is rarely noticed. In unified view removed and added lines are interleaved, so an ordinary drag crosses sides.

Decide what a cross-side drag in unified view should do. Options:
- clamp to the side the drag started on, keeping the removed lines selected and ignoring added lines;
- let a unified-view selection span both sides, which changes what a diff comment anchors to.

The second option changes the anchor model, so confirm it with the user before building it.

## Acceptance
- [ ] Dragging from removed lines over the matching added lines in unified view no longer moves the selection to the added side without warning
- [ ] A test covers the cross-side drag in unified view

Touches the same code as obelus-tgsm and obelus-c52b; do it with them or after them, not alongside.
