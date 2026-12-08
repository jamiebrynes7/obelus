---
# obelus-5t05
title: Decide one display for a session group across sidebar and header
status: completed
type: task
priority: normal
created_at: 2026-12-05T16:50:00Z
updated_at: 2026-12-08T21:41:22Z
parent: obelus-255b
---

Spawned by obelus-0e1w (ontological review). A session group is now shown three ways: the sidebar's visible label is the basename (group_name in ui/sidebar.rs), the sidebar's id and accessibility label use the raw full path, and the session header shows the path with the user home as ~ (display_path in ui/session_labels.rs). Group display is decided in two modules.

- [x] Move group_name next to display_path in obelus-protocol's path_display.rs (display_path moved there in d668d89)
- [x] Decide whether the sidebar's accessibility label should use display_path too, and whether the header's accessibility label should keep the full path for VoiceOver — decided: both accessibility labels use display_path; the sidebar's element id keeps the raw path; the visible sidebar label stays the basename
- [x] Sidebar group accessibility label uses display_path

## Summary of Changes

group_name (a group's directory name, the sidebar's visible label) moved from the app's sidebar into obelus-protocol's path_display.rs beside display_path, so every way a group is shown is decided in one module. The sidebar group's VoiceOver label now uses display_path, matching the session header (~/… under the user's home); its element id keeps the raw path as the lookup key. The sidebar takes its queue and open session as a SidebarSessions pair, with user_home passed alongside as the header takes it. The spec now says how the sidebar labels a group.
