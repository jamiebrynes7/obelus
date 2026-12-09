---
# obelus-78o4
title: Tidy the spacing of a saved comment card on a doc
status: todo
type: bug
created_at: 2026-12-09T16:01:54Z
updated_at: 2026-12-09T16:01:54Z
parent: obelus-fww2
---

From dogfooding (screenshot of a saved comment on a markdown doc): the card's Edit / Remove buttons sit alone on a row above the comment text, right-aligned, leaving a large gap and making the card look top-heavy; the excerpt line above the card also crowds it. Rework the saved card layout in crates/obelus-app/src/ui/annotation_card.rs (e.g. comment first with actions on the same row or a quieter footer, consistent padding) and capture before/after with the producing-ui-evidence skill.
