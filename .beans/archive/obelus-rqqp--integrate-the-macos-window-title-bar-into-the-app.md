---
# obelus-rqqp
title: Integrate the macOS window title bar into the app shell
status: completed
type: feature
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T16:05:08Z
parent: obelus-255b
---

From the e2e pass. The standard macOS title bar sits above the app as a separate strip. Make it part of the app shell (transparent/unified title bar, content drawn underneath, traffic lights inset into the sidebar) so the window looks like one surface.

## Summary of Changes

- The queue window opens with a transparent, unified title bar (`ui/title_bar.rs`: `unified_title_bar`), titled "Obelus", with the traffic lights at (14, 19): centred on a 52pt title bar row.
- The session header's top row is now that title bar row (`title_bar_row`), so the open session is not pushed down. The sidebar keeps a matching 52pt band that the traffic lights sit over. With the sidebar hidden, the header row pads its leading edge 80pt to clear the traffic lights, except in fullscreen (`TitleBarRows::placed`).
- The app owns title bar dragging (`app_owns_titlebar_drag`). A press on a title bar row that no control claimed moves the window once the pointer moves, and a double-click runs the system title bar action. This mirrors gpui-kit's `TitleBar` state machine, guards included. App-owned dragging avoids the click delay AppKit adds in native title bars on macOS 27.
- Tests cover the layout, the traffic-light clearance (and its fullscreen exception), a title bar control keeping its click, and drags from both rows reaching the platform.
- Follow-up: obelus-ehqm (the theme's now-unused `title_bar` colours).
