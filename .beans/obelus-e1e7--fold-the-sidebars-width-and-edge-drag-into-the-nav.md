---
# obelus-e1e7
title: Fold the sidebar's width and edge drag into the navigator's
status: todo
type: task
priority: deferred
created_at: 2026-12-05T16:24:42Z
updated_at: 2026-12-09T11:35:32Z
---

Follow-up from obelus-i85v (ontology review, pre-existing). SidebarWidth and SidebarEdgeDrag (ui/sidebar.rs) repeat the shape of NavigatorWidth and NavigatorEdgeDrag (ui/navigator.rs): a clamped width, a default, a drag listener and a resize handle. obelus-dgnl added a third copy: CommentsWidth and CommentsEdgeDrag (ui/comments_column.rs), resized from the leading edge, and moved the shared header to ui/column.rs. Fold the three into one clamped width and edge-drag shape, probably in ui/column.rs.
