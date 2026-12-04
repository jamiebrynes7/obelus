---
# obelus-174g
title: Take the ui-scenarios' verdict labels and ids from the app
status: todo
type: task
created_at: 2026-12-04T22:01:15Z
updated_at: 2026-12-04T22:01:15Z
---

Spawned by obelus-lycm (review findings).

crates/obelus-app/examples/ui-scenarios/scenarios/session_header.rs `stage(harness, verdict: &'static str)` is called with the literals "Request changes" and "Dismiss", and repeats the verdicts → popup → popup-menu → find_by_label path. obelus-lycm made `obelus_app::test_support::stage_verdict` read labels from `verdict_action`; the scenarios still keep their own copy, so renaming a label breaks them with a timeout or unwrap panic. They cannot call `stage_verdict` directly (they need a wait between opening the popup and clicking), so share the label source instead.

Also: the app-owned element ids "verdicts" and "decide" are string literals in both session_header.rs and test_support.rs; a rename fails at runtime, not compile time.

- [ ] Scenario staging takes a `Verdict` and gets its label from `verdict_action` (e.g. via test_support)
- [ ] The "verdicts" and "decide" ids are shared between session_header.rs and test_support.rs
