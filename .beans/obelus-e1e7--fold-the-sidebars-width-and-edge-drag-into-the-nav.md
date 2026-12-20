---
# obelus-e1e7
title: Fold the sidebar's width and edge drag into the navigator's
status: todo
type: task
priority: deferred
created_at: 2026-12-05T16:24:42Z
updated_at: 2026-12-20T10:20:32Z
parent: obelus-04d3
---

Follow-up from obelus-i85v (ontology review, pre-existing). SidebarWidth and SidebarEdgeDrag (ui/sidebar.rs) repeat the shape of NavigatorWidth and NavigatorEdgeDrag (ui/navigator.rs): a clamped width, a default, a drag listener and a resize handle. obelus-dgnl added a third copy: CommentsWidth and CommentsEdgeDrag (ui/comments_column.rs), resized from the leading edge, and moved the shared header to ui/column.rs. Fold the three into one clamped width and edge-drag shape, probably in ui/column.rs.

## Update (obelus-lys5)

obelus-lys5 gave the Comments column a hidden state too: CommentsColumn { hidden, width }, a hidden strip and comments_toggle in ui/comments_column.rs. These now twin NavigatorColumn, Navigator::hidden, NavigatorToggle and navigator_toggle in ui/navigator.rs. Fold the whole side column into ui/column.rs (width, edge drag, toggle and hidden strip), and keep the Comments column's reset-on-session-open (CommentsColumn::for_opened_session) as its own rule.


## Update (2026-12-20)

This is covered by obelus-mpsl under epic obelus-04d3. The Comments column becomes the Annotations column (obelus-gkbm).
