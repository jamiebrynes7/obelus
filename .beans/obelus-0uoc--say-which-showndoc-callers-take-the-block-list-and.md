---
# obelus-0uoc
title: Say which ShownDoc callers take the block list and which the block scroller
status: todo
type: task
priority: low
created_at: 2026-12-20T11:43:08Z
updated_at: 2026-12-20T11:43:08Z
---

Spawned by obelus-l8op (ontological review, pre-existing).

ShownDoc exposes both the raw scroll primitive (`block_list() -> &ListState`, before obelus-l8op `scroll() -> &ScrollHandle`) and its wrapper (`block_scroller() -> BlockScroller`, before `rows() -> DocRows`) with no stated rule for which callers use which. Today only annotate_view (to build the list) and ShownDoc's own tests take the raw state. Decide whether the list should be reached only through BlockScroller, or state the rule in names.
