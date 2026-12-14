---
# obelus-sqwh
title: Move the decide integration tests onto the shared verdict-menu helpers
status: completed
type: task
priority: normal
created_at: 2026-12-05T12:33:35Z
updated_at: 2026-12-05T13:29:37Z
---

Spawned by obelus-174g (ontological review, Entrenched).

obelus-174g gave the verdict menu one test-support home (`obelus_app::test_support`: open_verdict_menu, pick_offered_verdict, is_verdict_menu_open, is_verdict_staged, stage_verdict, choose_verdict) and moved the "verdicts"/"decide" ids into consts in ui/session_header.rs. The integration tests still keep their own copies: tests/decide_session.rs checks `label_of(window, "decide") == "Request changes"` / "Approve" / "Dismiss" and clicks "decide" directly; tests/reviewed_files.rs clicks "decide" too. A rename of the id or a change to verdict_action's wording breaks them at runtime only.

- [x] decide_session.rs asserts the staged verdict via is_verdict_staged(window, Verdict::…), including the Approve-by-default check
- [x] A test-support helper presses the staged verdict, and decide_session.rs and reviewed_files.rs use it instead of the "decide" literal

## Summary of Changes

Added `decide_with_staged_verdict` to `obelus_app::test_support` (it clicks DECIDE_ID; `choose_verdict` is now stage + decide_with_staged_verdict). decide_session.rs checks the staged verdict with `is_verdict_staged(window, Verdict::…)` instead of comparing the decide button's label, including the Approve-by-default checks, and both decide_session.rs and reviewed_files.rs press decide through the helper. No obelus-app test names the "decide" id or a verdict label any more.

Follow-ups: obelus-lant (report the actually-staged verdict on assertion failure), obelus-5mnw (the two meanings of "choose").
