---
# obelus-e1e7
title: Fold the sidebar's width and edge drag into the navigator's
status: todo
type: task
priority: deferred
created_at: 2026-12-05T16:24:42Z
updated_at: 2026-12-05T16:24:42Z
---

Follow-up from obelus-i85v (ontology review, pre-existing). SidebarWidth and SidebarEdgeDrag (ui/sidebar.rs) repeat the shape of NavigatorWidth and NavigatorEdgeDrag (ui/navigator.rs): a clamped width, a default, a drag listener and a resize handle. Unify them if the two columns ever need to behave alike.
