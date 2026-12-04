---
# obelus-uas1
title: Shorten the slowest tests by not sitting out real wait timings
status: todo
type: task
priority: low
created_at: 2026-12-04T18:48:18Z
updated_at: 2026-12-04T18:48:18Z
---

The test run takes ~63s in CI (dev profile, 445 tests, ~188s of test time across 3 cores), and a handful of tests dominate it. Measured in CI run 47395381379:

| Test | Time |
|---|---|
| obelus::cli wait::a_daemon_down_past_the_grace_exits_two_and_a_rerun_collects_the_decision | 9.7s |
| obelus::cli wait::waiting_with_no_daemon_running_exits_two | 5.3s |
| obelus::cli decide_in_app::each_button_releases_a_running_wait_with_its_decision_and_the_overall_comment | 4.7s |
| obelus::cli wait::a_wait_rides_out_a_daemon_restart_and_still_returns_the_decision | 4.0s |
| obelus::cli wait::a_blocked_wait_is_released_by_a_decision_and_prints_it | 2.4s |
| obelus::cli wait::a_decision_that_arrives_before_the_timeout_releases_the_wait | 2.4s |
| obelus-app::comment_on_diff (several tests) | 2.4-3.4s each |

The obelus::cli wait tests start the real binary, so they sit through the real constants in crates/obelus/src/commands/wait.rs: RESTART_GRACE (5s), POLL_INTERVAL (1s), POLL_REPLY_FLOOR (1s) and POLL_REPLY_CEILING (5s). The grace test alone waits out the 5s grace twice.

Choosing how is the decision here, so settle it before implementing:
- Let tests shorten the timings for the spawned binary (e.g. a hidden flag or environment variable read by obelus wait), keeping the end-to-end tests as they are.
- Or move the timing behaviour (grace, polling, reply timeouts) into unit tests against an injected clock, and keep only one or two short end-to-end tests.

The comment_on_diff tests are gpui UI tests; check separately whether they wait on wall-clock time or on real work before changing them.

- [ ] Decide how tests shorten the wait timings
- [ ] Shorten the obelus::cli wait and decide_in_app tests
- [ ] Look at why the comment_on_diff tests take ~3s each
- [ ] Compare the CI test run time before and after
