---
# obelus-5mnw
title: Give the verdict menu's 'Choose a verdict' and the choose_verdict test helper distinct words
status: todo
type: task
priority: low
created_at: 2026-12-05T13:29:23Z
updated_at: 2026-12-05T13:29:23Z
---

Spawned by obelus-sqwh (ontological review, Pre-existing).

"Choose" means two things: the verdict dropdown's accessibility label "Choose a verdict" (ui/session_header.rs) means opening the menu to pick a verdict — what the test helpers call open_verdict_menu / pick_offered_verdict — while the choose_verdict test helper (ui/test_support/verdict_menu.rs) means stage and then decide.

- [ ] Rename one side so each word means one thing (e.g. choose_verdict → stage_and_decide, or reword the label)
