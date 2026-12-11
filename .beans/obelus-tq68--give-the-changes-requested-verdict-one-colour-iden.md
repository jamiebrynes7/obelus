---
# obelus-tq68
title: Give the changes-requested verdict one colour identity
status: todo
type: task
created_at: 2026-12-11T18:06:22Z
updated_at: 2026-12-11T18:06:22Z
parent: obelus-g0or
---

The changes-requested verdict is drawn in the warning role by `verdict_color` (`crates/obelus-app/src/ui/verdict.rs`, the sidebar and the recorded decision) but its button uses `ButtonVariant::Danger`, the error role. One verdict has two colours. Pick one role for it and use it in both places. Raised by the ontological review of obelus-vfsy.

## Acceptance criteria

- [ ] The changes-requested label, sidebar status and verdict button take their colour from the same palette role, in light and dark.
