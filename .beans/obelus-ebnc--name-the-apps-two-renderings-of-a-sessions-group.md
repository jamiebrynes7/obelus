---
# obelus-ebnc
title: Name the app's two renderings of a session's group
status: todo
type: task
priority: normal
created_at: 2026-12-06T18:08:26Z
updated_at: 2026-12-20T10:20:33Z
---

Follow-up from obelus-0s34's ontological review (pre-existing).

The app renders a session's group two ways: the session header uses `display_path` (`~/…` under the user's home, now in obelus-protocol), and the sidebar heading uses `group_name` (the last path component, crates/obelus-app/src/ui/sidebar.rs). Neither is tied to the other or named as a concept, and the notification banner (obelus-0s34) now reuses the header's rendering.

- [ ] Decide whether the two renderings are distinct concepts (full label vs short heading) and name them where they live, or collapse them into one


## Update (2026-12-20)

obelus-cfei moves `group_name` from obelus-protocol into obelus-app.
