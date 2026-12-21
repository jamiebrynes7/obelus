---
# obelus-830n
title: Fix flaky a_decided_session_opened_by_url_before_the_queue_arrives_is_listed_under_done
status: completed
type: bug
priority: normal
created_at: 2026-12-16T21:04:55Z
updated_at: 2026-12-16T21:07:10Z
---

The test needs a URL opened before the queue arrives, but only hopes the daemon is slower than the first frame, and panics when it is not: once in CI on PR #228, and once in 150 local runs.

- [x] Make the order certain rather than likely
- [x] Repeat the test under load to confirm

## Summary of Changes

Replaced the done_view.rs test with a window.rs unit test that opens the session while obelusd is down and then puts the decided session in the queue itself, so nothing races. Stopping and restarting the daemon in the old test was rejected: the reconnect opens the waiting session again, which also switches to Done, so the test would pass without the queue observer's call it is there to guard. The new test fails when that call is removed, and passed 960 of 960 runs, 16 at a time.
