---
# obelus-9miu
title: Settle and write down which session opens when the open one stops pending
status: completed
type: task
priority: normal
created_at: 2026-12-01T12:00:43Z
updated_at: 2026-12-02T20:26:41Z
---

Spawned by obelus-q6w6 (ontological and code review).

obelus-q6w6 opens the session listed after the departed one in sidebar order, else the nearest earlier one, else nothing. The spec (GUI section) only states the rule for "after submitting" and says nothing about the fallback to an earlier session or about departures other than a decision.

Open policy question: when a resubscribe snapshot drops every session the window knew and brings only new ones (the daemon does not reload sessions on restart), the content pane goes blank while the sidebar lists pending work. Should it fall back to the first pending session instead?

## Acceptance criteria
- [x] The spec's GUI section states which session opens when the open one stops pending, including the earlier-session fallback
- [x] The all-new-snapshot case is decided, and `PendingOrder::replacement_for` matches the decision

## Summary of Changes

The premise behind the open question was stale: obelusd rebuilds its index from `sessions/` at startup, so a resubscribe brings only new sessions only if session directories are deleted by hand, the daemon root changes, or every known session fails to load. The user decided to keep the current behaviour: nothing opens in that case, and the user picks a session from the sidebar. `PendingOrder::replacement_for` already does this, so the code is unchanged.

- Spec, GUI Behaviour: a new bullet says which session opens when the open one stops pending, whether it was decided here, decided by another client, or found decided or absent on resubscribe. It is the next one in the sidebar's pending list, else the nearest earlier one, counting only sessions that list held just before the departure. With none, the open session closes. A session opened from Done stays open until it is pruned. The header bullet now points to this bullet instead of stating a narrower rule.
- New window test `a_session_that_first_appears_as_the_open_one_leaves_is_not_opened_in_its_place` pins the decision end to end. Mutation-checked: a first-pending fallback fails it.

Follow-up: obelus-3ss9 (spec terminology: selected vs open, snapshot).
