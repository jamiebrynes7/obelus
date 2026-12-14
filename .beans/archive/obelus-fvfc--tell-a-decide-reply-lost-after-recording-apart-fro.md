---
# obelus-fvfc
title: Tell a decide reply lost after recording apart from a decision that was not recorded
status: completed
type: task
priority: normal
created_at: 2026-12-02T09:06:26Z
updated_at: 2026-12-02T20:00:43Z
---

Spawned by obelus-k8lt (code review suggestions 2 and 3).

When obelusd records a decision but the reply never reaches the app (the socket drops after the write), the decision bar says "The decision was not recorded." A retry then fails with `already_decided`. Things correct themselves once the decided event or a resubscribe takes the session out of pending, but the message is wrong until then.

- [x] Treat an `already_decided` rejection from `Link::decide` as `Submission::Recorded`, or word the alert so it does not claim the decision is lost
- [x] Pin with a test: when a decided event arrives before the decide reply, the reply outcome is dropped and no not-recorded alert appears for the next session

## Summary of Changes

`Link::decide` now resolves to `Result<()>`. On an `already_decided` rejection it fetches the stored decision over the same connection, and counts the decide as recorded when the stored ruling is the one it sent, so a retry after a lost reply lands in `Submission::Recorded` with no alert. A different stored ruling (another window won, or the reviewer changed the ruling before retrying) keeps the rejection, so the spec's rule that the first decision stands still holds, and the alert's reason names the session as already decided. If the lookup itself fails, the original rejection is kept.

Tests: link unit tests for same-ruling, different-ruling and unknown-session decides against a real TestDaemon. Integration test `a_decide_reply_that_lands_after_the_decided_event_leaves_the_next_session_alone` uses a `DecideHoldingDaemon` fake that holds the decide reply until the decided event has moved the app on, then checks that no not-recorded alert appears for the next session. A mutation routing the outcome to the open session fails it.

The spec's failure-mode row for `decide` on an already-decided session now names the lost-reply retry. Follow-up: obelus-k60a (share one scriptable fake obelusd).
