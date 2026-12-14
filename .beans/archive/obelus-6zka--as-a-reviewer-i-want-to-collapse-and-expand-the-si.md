---
# obelus-6zka
title: As a reviewer, I want to collapse and expand the sidebar
status: completed
type: feature
priority: normal
created_at: 2026-12-02T11:51:40Z
updated_at: 2026-12-02T14:19:32Z
parent: obelus-255b
---

Raised in the end-to-end review of session ob-as7ec3 on 2026-12-02 (review of #47-#49).

## Acceptance
- [x] A control collapses the sidebar so the content takes the full width
- [x] The same control expands it again

## Summary of Changes

A Hide/Show sidebar icon button leads the session header (and a one-row header while a session is loading or unavailable). Hiding removes the sidebar so the content takes the full width; the same button brings it back. Per acceptance feedback, with no open session the sidebar is always shown and the button is absent, and closing the open session shows the sidebar again; auto-advance to the next pending session keeps it hidden. Covered by integration tests (content left edge at 0 when hidden) and window unit tests, plus a `sidebar-hidden` UI scenario. Follow-ups: obelus-1icr (keyboard shortcut), obelus-eg4c (header height while loading).
