---
# obelus-q6w6
title: Close or mark the open session when it leaves the queue
status: completed
type: task
priority: normal
created_at: 2026-11-30T19:59:03Z
updated_at: 2026-12-01T12:00:52Z
---

Spawned by obelus-hysz (code review suggestion 3).

`QueueWindow` keeps showing the open session after its sidebar row disappears, whether the session was decided, pruned or dropped by a resubscribe snapshot. obelus-k8lt (decide) and obelus-4jez (history) inherit this. The spec says that after submitting, the next pending session is selected.

## Acceptance criteria
- [x] When the open session leaves the pending list, the content pane follows the spec's rule (select the next pending session, or show it read-only as Done)

## Summary of Changes

When the open session stops pending (e.g. dropped by a resubscribe snapshot, and later decided), `QueueWindow` opens the session listed after it in sidebar order, skipping ones that left along with it, else the nearest earlier one, else shows nothing. Done does not exist yet (obelus-4jez), so the read-only branch of the criterion is not reachable.

- `queue/pending_order.rs`: `PendingOrder` is the sidebar order of pending ids (built from `pending_groups`), with `replacement_for(departed, remaining)`.
- `OpenSession::close` returns to `Nothing`.
- `QueueWindow` remembers the last pending order and, on each queue change, reacts only when the open session was pending before and is not now. A session that was never pending (future history/URL opens) is left alone. A stale in-flight fetch is still dropped by the existing `is_loading` guard.
- Tests: unit tests for `PendingOrder` and `close`; window tests for next session, last one leaving, others leaving, and a never-pending open session.

Follow-up: obelus-9miu (spec wording, and the all-new-snapshot fallback).
