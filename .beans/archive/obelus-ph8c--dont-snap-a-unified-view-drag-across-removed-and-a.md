---
# obelus-ph8c
title: Don't snap a unified-view drag across removed and added lines to the added side
status: completed
type: feature
priority: normal
created_at: 2026-12-03T20:53:20Z
updated_at: 2026-12-04T21:50:49Z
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
- [x] Dragging from removed lines over the matching added lines in unified view no longer moves the selection to the added side without warning
- [x] A test covers the cross-side drag in unified view

Touches the same code as obelus-tgsm and obelus-c52b; do it with them or after them, not alongside.

## Decisions (2026-12-04)

Settled with the user while starting this bean:

- **Behaviour:** a unified-view selection may span both sides. Clamping to the start side was rejected.
- **Wire format:** review annotations carry per-side ranges, `old: {file, lines}` and/or `new: {file, lines}` with at least one present, instead of `side`/`file`/`lines`. Annotate (markdown) annotations keep `{file, lines}`. The quote holds the spanned text in patch order. The protocol isn't in active use yet, so this is a clean break: no compatibility for stored records or old agents. Update the spec (`docs/specs/2026-11-28-obelus.md`, decision JSON section) and the agent-facing skill doc to match.
- **Folded in:** obelus-tgsm and obelus-c52b are now children of this bean and land in the same PR. The one-side rule becomes "one predicate decides whether a diff line selection can be anchored": one side, or cross-side in unified view, with every line carried. Each gesture restarts through that predicate.
- **Row order:** turning a cross-side `DiffLineRange` into old/new ranges (and back again to redraw a recorded annotation) needs patch row order. Use `DiffFile::source_lines()` from gpui-kit 0.12 (obelus-m442). It reports a context line once, at its modified position. Derive its old line as `new − additions before it + deletions before it` within the file, and test that against reference-fragment files (`DiffFile::unchanged`).
- **Upstream follow-up:** offer longbridge/gpui-kit a small `DiffFile` accessor that gives a context row both positions (same shape as #4139), then drop the derivation once it's released.

## Plan
- [x] Protocol: per-side review anchor replaces `side`/`file`/`lines`; spec and skill doc updated
- [x] App: `LineAnchor` builds old/new ranges from a cross-side range via `source_lines()`, and rebuilds the `DiffLineRange` from a recorded annotation
- [x] App: one anchorability predicate and one restart place per gesture (obelus-tgsm, obelus-c52b); marker drag may cross sides in unified view
- [x] Location text shows both ranges (e.g. `old lines 40–42, new lines 40–41`)
- [x] File the upstream gpui-kit accessor follow-up bean

## Decisions (2026-12-04, while implementing)

- **Context rows count on the new side only.** `source_lines()` reports an added line and a context line identically, so the derivation above can't tell them apart. A cross-side selection's `old` range covers the removed lines it spans; context and added lines go in `new`. The upstream accessor follow-up could later add context lines' old numbers.
- There is no agent-facing skill doc in the repo; the spec is the only doc updated.

## Summary of Changes

- **Protocol:** `Annotation` carries an `Anchor`: `File(FileLines)` for annotate sessions (`file`, `lines`), or `Diff(DiffLines)` for reviews (`old`, `new` or both, each `{file, lines}`). Decoding rejects mixed or empty anchors. `Side` is gone and `PROTOCOL_VERSION` is 3.
- **Store:** the decision record is format version 2, with a mirrored `AnchorRecord`. v1 records are not read (clean break), and loading skips them.
- **App:** a unified-view selection may span removed and added lines. `LineAnchor::of` turns it into old/new ranges using `DiffFile::source_lines()` patch order; context rows count on the new side. `LineAnchor` stores its `DiffLines` and last line, and rebuilds both from a recorded annotation. `ReviewDiff::anchor_of` is the one anchorability predicate (obelus-tgsm, obelus-c52b). The location reads e.g. `src/socket.rs · old lines 4–5, new lines 4–7`.
- **Spec:** the decision JSON and the review UI text describe the per-side anchor.
- **Tests:** unit tests for cross-side anchors, round trips and interior context lines. Integration tests for the unified line-number and marker drags across sides, and the split marker drag that restarts. Scenario `diff-lines-commented-across-sides`.

Follow-ups: obelus-mnfj (gpui-kit accessor; context lines and drags from a context old number), obelus-29ft (selection styling), obelus-j4zr (rename `LineAnchor`), obelus-c7sb (anchor kind vs subject).
