---
# obelus-99i6
title: Move focus sensibly when the overall comment is hidden
status: todo
type: task
priority: low
created_at: 2026-12-02T13:45:54Z
updated_at: 2026-12-02T13:45:54Z
---

Follow-up from obelus-tdx5 review. Hiding the overall comment field (Comment toggle in the session header) while its textarea has focus leaves focus on a handle that is no longer rendered; nothing moves it. Check by hand whether keyboard input or shortcuts misbehave afterwards, and if so return focus to the content pane.

- [ ] Reproduce focus after hiding the comment from the keyboard
- [ ] Return focus somewhere sensible if it is lost
