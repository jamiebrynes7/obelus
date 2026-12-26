---
# obelus-9459
title: Name why a diff line range reads differently to a screen reader than in a location
status: todo
type: task
priority: deferred
created_at: 2026-12-26T19:26:25Z
updated_at: 2026-12-26T19:26:25Z
---

Spotted in obelus-vq8q's ontological review, pre-existing. The start-comment button's accessible label says "lines 12 to 18" (crates/obelus-app/src/ui/diff.rs) while a recorded location says "lines 12–18" (LocationLabel in ui/annotation.rs). Probably deliberate for screen readers, but nothing names the difference, so the two can drift.

## Todo

- [ ] Confirm the difference is deliberate and make it one labelling concept with a spoken and a shown form, or unify the copy
