---
# obelus-51cm
title: Keep the poll_until timing test from flaking under CI load
status: todo
type: bug
priority: normal
created_at: 2026-12-19T18:42:54Z
updated_at: 2026-12-19T18:42:54Z
---

Found while landing obelus-r2mj (PR #245); just as true on main.

`test_support::ui_waiting::tests::a_condition_met_later_is_waited_for` (crates/obelus-app/src/test_support/ui_waiting.rs) waits for a condition met on the third check, within a 50ms `SHORT_DEADLINE` and a 10ms `UI_POLL`. On a loaded CI runner the sleeps overshoot, the deadline passes before the third check, and nextest fails the whole flake check (seen in run 50524628303: `timed out waiting until met`, test took 0.246s).

## Acceptance criteria

- [ ] The test's outcome does not depend on how long `thread::sleep` actually sleeps, e.g. by giving the waited-for case a deadline far above the poll interval, or by injecting the clock
- [ ] The never-met case still times out quickly
