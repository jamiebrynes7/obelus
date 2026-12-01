---
# obelus-9miu
title: Settle and write down which session opens when the open one stops pending
status: todo
type: task
created_at: 2026-12-01T12:00:43Z
updated_at: 2026-12-01T12:00:43Z
---

Spawned by obelus-q6w6 (ontological and code review).

obelus-q6w6 opens the session listed after the departed one in sidebar order, else the nearest earlier one, else nothing. The spec (GUI section) only states the rule for "after submitting" and says nothing about the fallback to an earlier session or about departures other than a decision.

Open policy question: when a resubscribe snapshot drops every session the window knew and brings only new ones (the daemon does not reload sessions on restart), the content pane goes blank while the sidebar lists pending work. Should it fall back to the first pending session instead?

## Acceptance criteria
- [ ] The spec's GUI section states which session opens when the open one stops pending, including the earlier-session fallback
- [ ] The all-new-snapshot case is decided, and `PendingOrder::replacement_for` matches the decision
