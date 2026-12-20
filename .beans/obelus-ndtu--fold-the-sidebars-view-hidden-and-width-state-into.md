---
# obelus-ndtu
title: Fold the sidebar's view, hidden and width state into one value
status: todo
type: task
priority: low
created_at: 2026-12-02T15:43:25Z
updated_at: 2026-12-20T10:20:32Z
parent: obelus-255b
---

Raised by the ontological review of obelus-kt1y.

QueueWindow holds the sidebar's presentation state as three loose fields (sidebar_view, sidebar_hidden, sidebar_width), each with its own implicit rule for what happens when the open session closes: close_open_session resets sidebar_hidden, is_sidebar_hidden also gates on an open session, and view and width are never reset. Fold them into one sidebar-state value owned by ui/sidebar.rs, with the close/reset rule as a method on it, so the next piece of sidebar state does not add a fourth implicit rule.

- [ ] One sidebar state value in ui/sidebar.rs holds view, hidden and width
- [ ] The reset-on-close rule is a method on it; behaviour and tests unchanged


## Update (2026-12-20)

The code-organization epic obelus-04d3 groups the window's layout fields into a `WindowLayout` when `ui/window.rs` splits into `ui/window/` (obelus-zxxn). Fold this in there.
