---
# obelus-7a4y
title: Share the drive-the-app helpers between obelus-app tests and ui-scenarios
status: completed
type: task
priority: low
created_at: 2026-12-01T10:13:31Z
updated_at: 2026-12-19T16:19:35Z
parent: obelus-2au4
---

Spawned by obelus-utsx (ontological review).

RECONNECT_INTERVAL, UI_DEADLINE, UI_POLL, start_app and wait_until are copied in tests/queue_window.rs, tests/markdown_doc.rs, tests/review_diff.rs and (as the Harness struct) examples/ui-scenarios/harness.rs. The spec says scenario waiting uses the same deadline-and-poll semantics as the tests; with four copies that contract can drift silently.

Obstacle: the tests use TestAppContext and panic; the example uses HeadlessAppContext and returns Err.

## Todo
- [x] Decide: one shared module generic over the context, or move the tests onto Harness

  Decided with the user: a context-agnostic core (constants plus the poll loop) in obelus_app::test_support, with a panicking TestAppContext wrapper for the tests that Harness also builds on. Covers all 14 files in crates/obelus-app/tests that now carry a copy (not only the three named above) and the copy in crates/obelus/tests/cli/decide_in_app.rs. The window.rs unit tests cannot reach test_support and are left to obelus-160k.
- [x] Remove the duplicated constants and poll loops

## Summary of Changes

The duplicated drive-the-app helpers now live once in obelus_app::test_support:
- ui_waiting.rs: UI_DEADLINE, UI_POLL, poll_until (the context-free deadline-and-poll loop, returning anyhow::Result), and a panicking #[track_caller] wait_until for TestAppContext built on it. Unit tests pin the loop: check, then deadline, then sleep.
- starting_the_app.rs (renamed from app_entry_points.rs): RECONNECT_INTERVAL, test_config, start_app and start_app_for_user, with start_and_wait_for_window folded into start_app_for_user.

All 14 files in crates/obelus-app/tests, the ui-scenarios Harness (wait_until on poll_until, start on test_config) and crates/obelus/tests/cli/decide_in_app.rs now use them. The two comment tests' inline Config starts became start_app.

Review follow-ons fixed here: the CLI tests' RELEASE_DEADLINE and output_within moved into tests/cli/support.rs, shared by wait.rs and decide_in_app.rs. decide_session.rs times its daemon channel waits with a local DAEMON_DEADLINE rather than UI_DEADLINE. appearance.rs's helper is now start_app_with_configured_appearance.

Follow-ups: obelus-160k (window.rs unit tests), obelus-1cme (settle loops).
