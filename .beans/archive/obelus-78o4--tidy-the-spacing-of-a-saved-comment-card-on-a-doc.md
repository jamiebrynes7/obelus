---
# obelus-78o4
title: Tidy the spacing of a saved comment card on a doc
status: completed
type: bug
priority: normal
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-09T18:09:09Z
parent: obelus-fww2
---

From dogfooding (screenshot of a saved comment on a markdown doc): the card's Edit / Remove buttons sit alone on a row above the comment text, right-aligned, leaving a large gap and making the card look top-heavy; the excerpt line above the card also crowds it. Rework the saved card layout in crates/obelus-app/src/ui/annotation_card.rs (e.g. comment first with actions on the same row or a quieter footer, consistent padding) and capture before/after with the producing-ui-evidence skill.

## Summary of Changes

- A saved comment card with no location (a doc comment) now shows the comment first, with its actions on the same row, level with the first line. A card with a location (a diff comment) keeps the location and actions on one header row.
- Edit and Remove are icon buttons (pencil, trash) with tooltips and accessible names; Pencil and Trash are bundled in the app's icons.
- More space between a comment's excerpt line and its card in the comments column.
- The finished-annotation card moved from recorded_decision.rs into its own finished_annotation.rs module.
- New ui-scenario doc-multi-line-comment-saved; a diff test checks the Edit/Remove accessible names.
- Follow-up: obelus-ic0u (location vs located naming).
