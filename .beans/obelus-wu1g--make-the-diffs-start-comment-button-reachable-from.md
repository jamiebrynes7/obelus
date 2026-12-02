---
# obelus-wu1g
title: Make the diff's start-comment button reachable from the keyboard
status: todo
type: task
created_at: 2026-12-02T15:59:39Z
updated_at: 2026-12-02T15:59:39Z
---

Deferred from the code review of obelus-pnta.

The hover "+" that starts a comment on a diff line (`start_comment_button` in crates/obelus-app/src/ui/diff.rs) has `Role::Button` and a side-aware label, but it can't take focus or be activated from the keyboard. It also stays in the accessibility tree at opacity 0 on the last hovered row after the pointer leaves the diff.

## Todo
- [ ] The start-comment button can be focused and activated from the keyboard
- [ ] An invisible marker is not announced as a control
