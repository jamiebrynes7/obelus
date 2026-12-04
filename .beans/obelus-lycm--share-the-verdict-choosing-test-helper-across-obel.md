---
# obelus-lycm
title: Share the verdict-choosing test helper across obelus-app and CLI tests
status: completed
type: task
priority: normal
created_at: 2026-12-03T21:51:08Z
updated_at: 2026-12-04T22:01:19Z
---

Spawned by obelus-iyqs (review findings).

`choose_verdict` / `stage_verdict` are near-copies in crates/obelus-app/tests/{decide_session,comment_on_diff,done_view}.rs and crates/obelus/tests/cli/decide_in_app.rs. Each repeats `verdict_action`'s verdict-to-label table. obelus-iyqs had to edit all four the same way.

Also missing: a test that staging is refused while a verdict is sending. `DecisionDraft::stage_verdict` ignores input unless the draft is editable, but only the disabled button guards it in the UI, so deleting the guard fails no test.

- [x] One shared helper for staging and deciding a verdict, with labels taken from (or checked against) `verdict_action`
- [x] A test pinning that staging does nothing while a verdict is sending

## Summary of Changes

- obelus-app gains a `test-support` feature and `obelus_app::test_support` module (same pattern as obelus-protocol/obelusd) holding the one `stage_verdict`/`choose_verdict`, which reads menu labels from `verdict_action`. obelus-app dev-depends on itself with the feature; the obelus CLI's dev-dep enables it. The four near-copies are gone.
- `ui::window` tests gain `a_verdict_cannot_be_staged_while_the_decision_is_sending`: stages ChangesRequested, begins sending, tries to stage Dismissed, and asserts ChangesRequested stands. Verified it fails with the `is_editable()` guard removed.

Follow-ups: obelus-174g (ui-scenarios labels/ids), obelus-0zob (one home for shared helpers; CLI listed check).
