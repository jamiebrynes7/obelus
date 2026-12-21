---
# obelus-eggo
title: Give the pending sidebar a header
status: completed
type: feature
priority: normal
created_at: 2026-12-16T20:10:39Z
updated_at: 2026-12-16T20:27:03Z
---

With nothing pending the sidebar is blank and looks broken. Give the Pending view an always-visible header, like the Done view has.

Decided: the header reads Pending with the count of pending sessions (0 included). Trying muted small capitals on both the Pending and Done headers; the user judges the render before the style is settled.

- [x] Prototype and render light and dark
- [x] User picks the style (muted capitals; acceptance ob-4qiyx0 approved)
- [x] Tests (no separate spec, at the user's request)
- [x] Code review (ob-o7o8gp approved)

## Summary of Changes

The Pending view has a header, PENDING with the count of pending sessions, shown whenever obelusd is connected, 0 included, so an empty queue reads as an empty list. The Done header shares its style: small muted capitals over a divider at the same height. VoiceOver reads the Pending header as "N pending". Covered by tests in queue_window.rs and done_view.rs; the main design doc's sidebar bullet describes it.
