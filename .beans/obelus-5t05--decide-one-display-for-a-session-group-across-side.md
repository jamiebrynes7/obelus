---
# obelus-5t05
title: Decide one display for a session group across sidebar and header
status: todo
type: task
created_at: 2026-12-05T16:50:00Z
updated_at: 2026-12-05T16:50:00Z
parent: obelus-255b
---

Spawned by obelus-0e1w (ontological review). A session group is now shown three ways: the sidebar's visible label is the basename (group_name in ui/sidebar.rs), the sidebar's id and accessibility label use the raw full path, and the session header shows the path with the user home as ~ (display_path in ui/session_labels.rs). Group display is decided in two modules.

- [ ] Move group_name next to display_path in session_labels.rs
- [ ] Decide whether the sidebar's accessibility label should use display_path too, and whether the header's accessibility label should keep the full path for VoiceOver
