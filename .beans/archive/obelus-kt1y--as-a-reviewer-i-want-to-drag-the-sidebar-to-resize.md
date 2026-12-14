---
# obelus-kt1y
title: As a reviewer, I want to drag the sidebar to resize it
status: completed
type: feature
priority: normal
created_at: 2026-12-02T11:51:40Z
updated_at: 2026-12-02T15:43:30Z
parent: obelus-255b
---

Raised in the end-to-end review of session ob-as7ec3 on 2026-12-02 (review of #47-#49).

## Acceptance
- [x] The sidebar edge can be dragged to change its width, within sensible bounds
- [x] The chosen width survives switching sessions

## Summary of Changes

The sidebar trailing edge is now gpui-component's resize_handle. Dragging it sets a SidebarWidth (clamped 200-560px, default 280px) held on QueueWindow, so it survives switching sessions and hiding/showing the sidebar. The open session keeps at least 360px: a narrowed window shrinks a wide sidebar first (down to 200px). Tests cover dragging, clamping, persistence across sessions and the narrowed window; a sidebar-resized UI scenario renders it.

Follow-ups: obelus-ndtu (one sidebar state value), obelus-fm62 (no jump when grabbing the edge).
