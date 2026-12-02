---
# obelus-vmg6
title: As a reviewer, I want a diff review to show its file tree and title
status: todo
type: feature
priority: normal
created_at: 2026-12-02T11:51:40Z
updated_at: 2026-12-02T13:13:15Z
parent: obelus-255b
blocked_by:
    - obelus-tdx5
---

Raised in the end-to-end review of session ob-as7ec3 on 2026-12-02 (review of #47-#49).

While a diff is open, the sidebar should show the review's file tree (selecting a file scrolls to it) instead of the queue. The header carries the review title alongside the unified/split toggle, plus a back action to the queue, as the Done view already has.

## Acceptance
- [ ] Opening a diff swaps the sidebar to the review's file tree
- [ ] Selecting a file in the tree brings it into view
- [ ] The header shows the review title, the unified/split toggle and a back action
- [ ] Back returns the sidebar to the queue
