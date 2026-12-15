---
# obelus-tq68
title: Give the changes-requested verdict one colour identity
status: completed
type: task
priority: normal
created_at: 2026-12-11T18:06:22Z
updated_at: 2026-12-15T16:47:05Z
parent: obelus-g0or
---

The changes-requested verdict is drawn in the warning role by `verdict_color` (`crates/obelus-app/src/ui/verdict.rs`, the sidebar and the recorded decision) but its button uses `ButtonVariant::Danger`, the error role. One verdict has two colours. Pick one role for it and use it in both places. Raised by the ontological review of obelus-vfsy.

## Acceptance criteria

- [x] The changes-requested label, sidebar status and verdict button take their colour from the same palette role, in light and dark.

## Summary of Changes

Changes requested now uses the warning (amber) role everywhere. `ui/verdict.rs` decides each verdict's tone once, in a private `VerdictTone` (Success, Warning, Neutral). The label colour, the button variant, whether the button is a status button, and the solid divider all derive from that tone, so they cannot drift apart again. The button moved from `Danger` to `Warning`. The spec's header paragraph used to call the red button a deliberate choice; it now says Request changes is amber and that a verdict keeps one colour wherever it is drawn. Tests check that each status verdict's button, and its solid divider, is painted in the verdict's colour in light and dark. The user approved the rendered before/after in an acceptance pass.

The ontological review raised two pre-existing findings, filed as obelus-baql and obelus-0cet; the user scrapped both in code review.
