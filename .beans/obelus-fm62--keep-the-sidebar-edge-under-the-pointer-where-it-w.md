---
# obelus-fm62
title: Keep the sidebar edge under the pointer where it was grabbed
status: todo
type: task
priority: low
created_at: 2026-12-02T15:43:25Z
updated_at: 2026-12-02T15:43:25Z
parent: obelus-255b
---

Raised by the code review of obelus-kt1y.

The sidebar resize sets the width to the pointer's x minus the sidebar's left, so grabbing the 5px band anywhere but its outermost pixel makes the edge jump up to 4px to the pointer on the first move. Record the grab offset in the SidebarEdgeDrag payload (on_drag receives the cursor offset) and subtract it.

- [ ] The edge does not jump when a drag starts
- [ ] The drag tests and the sidebar-resized scenario grab from the handle rather than inferring it from the content's left edge
