---
# obelus-ph8c
title: Don't snap a unified-view drag across removed and added lines to the added side
status: todo
type: feature
priority: normal
created_at: 2026-12-03T20:53:20Z
updated_at: 2026-12-04T19:03:07Z
blocked_by:
    - obelus-m442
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

## Decisions (2026-12-04)

Settled with the user while starting this bean:

- **Behaviour:** a unified-view selection may span both sides. Clamping to the start side was rejected.
- **Wire format:** review annotations carry per-side ranges, `old: {file, lines}` and/or `new: {file, lines}` with at least one present, instead of `side`/`file`/`lines`. Annotate (markdown) annotations keep `{file, lines}`. The quote holds the spanned text in patch order. The protocol isn't in active use yet, so this is a clean break: no compatibility for stored records or old agents. Update the spec (`docs/specs/2026-11-28-obelus.md`, decision JSON section) and the agent-facing skill doc to match.
- **Folded in:** obelus-tgsm and obelus-c52b are now children of this bean and land in the same PR. The one-side rule becomes "one predicate decides whether a diff line selection can be anchored": one side, or cross-side in unified view, with every line carried. Each gesture restarts through that predicate.
- **Row order:** turning a cross-side `DiffLineRange` into old/new ranges (and back again to redraw a recorded annotation) needs patch row order. Use `DiffFile::source_lines()` from gpui-kit 0.12 (obelus-m442). It reports a context line once, at its modified position. Derive its old line as `new − additions before it + deletions before it` within the file, and test that against reference-fragment files (`DiffFile::unchanged`).
- **Upstream follow-up:** offer longbridge/gpui-kit a small `DiffFile` accessor that gives a context row both positions (same shape as #4139), then drop the derivation once it's released.

## Plan
- [ ] Protocol: per-side review anchor replaces `side`/`file`/`lines`; spec and skill doc updated
- [ ] App: `LineAnchor` builds old/new ranges from a cross-side range via `source_lines()`, and rebuilds the `DiffLineRange` from a recorded annotation
- [ ] App: one anchorability predicate and one restart place per gesture (obelus-tgsm, obelus-c52b); marker drag may cross sides in unified view
- [ ] Location text shows both ranges (e.g. `old lines 40–42, new lines 40–41`)
- [ ] File the upstream gpui-kit accessor follow-up bean
