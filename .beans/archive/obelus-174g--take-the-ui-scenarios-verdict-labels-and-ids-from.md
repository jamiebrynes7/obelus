---
# obelus-174g
title: Take the ui-scenarios' verdict labels and ids from the app
status: completed
type: task
priority: normal
created_at: 2026-12-04T22:01:15Z
updated_at: 2026-12-05T13:19:44Z
---

Spawned by obelus-lycm (review findings).

crates/obelus-app/examples/ui-scenarios/scenarios/session_header.rs `stage(harness, verdict: &'static str)` is called with the literals "Request changes" and "Dismiss", and repeats the verdicts → popup → popup-menu → find_by_label path. obelus-lycm made `obelus_app::test_support::stage_verdict` read labels from `verdict_action`; the scenarios still keep their own copy, so renaming a label breaks them with a timeout or unwrap panic. They cannot call `stage_verdict` directly (they need a wait between opening the popup and clicking), so share the label source instead.

Also: the app-owned element ids "verdicts" and "decide" are string literals in both session_header.rs and test_support.rs; a rename fails at runtime, not compile time.

- [x] Scenario staging takes a `Verdict` and gets its label from `verdict_action` (e.g. via test_support)
- [x] The "verdicts" and "decide" ids are shared between session_header.rs and test_support.rs

## Summary of Changes

The "verdicts" and "decide" ids are now VERDICTS_ID and DECIDE_ID in ui/session_header.rs. A new module, ui/test_support/verdict_menu.rs (the test-support-gated ui/test_support/ now holds it and listed_sessions.rs, the readers of the ui's own ids), drives the menu through those ids and verdict_action: open_verdict_menu, is_verdict_menu_open (scoped under the verdicts element), pick_offered_verdict, is_verdict_staged (polls safely before the button exists), plus stage_verdict and choose_verdict moved there. test_support re-exports them, and the ui-scenarios stage a Verdict rather than a label string. The verdict_action re-export from ui/mod.rs is gone.
