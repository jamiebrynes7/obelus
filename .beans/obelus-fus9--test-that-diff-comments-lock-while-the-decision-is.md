---
# obelus-fus9
title: Test that diff comments lock while the decision is sending
status: todo
type: task
created_at: 2026-12-02T09:52:34Z
updated_at: 2026-12-02T09:52:34Z
---

Spawned by obelus-9eub (code review suggestion). Comment boxes and their Remove buttons are disabled, and new selections add no box, while a decision is sending (DecisionDraft::is_editable). No test pins this. Add a gpui test that holds the decide reply (or checks the Sending state) and asserts the textarea and Remove are disabled.

- [ ] A test fails if a comment stays editable while the decision is sending
