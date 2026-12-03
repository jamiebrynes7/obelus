---
# obelus-lycm
title: Share the verdict-choosing test helper across obelus-app and CLI tests
status: todo
type: task
created_at: 2026-12-03T21:51:08Z
updated_at: 2026-12-03T21:51:08Z
---

Spawned by obelus-iyqs (review findings).

`choose_verdict` / `stage_verdict` are near-copies in crates/obelus-app/tests/{decide_session,comment_on_diff,done_view}.rs and crates/obelus/tests/cli/decide_in_app.rs. Each repeats `verdict_action`'s verdict-to-label table. obelus-iyqs had to edit all four the same way.

Also missing: a test that staging is refused while a verdict is sending. `DecisionDraft::stage_verdict` ignores input unless the draft is editable, but only the disabled button guards it in the UI, so deleting the guard fails no test.

- [ ] One shared helper for staging and deciding a verdict, with labels taken from (or checked against) `verdict_action`
- [ ] A test pinning that staging does nothing while a verdict is sending
