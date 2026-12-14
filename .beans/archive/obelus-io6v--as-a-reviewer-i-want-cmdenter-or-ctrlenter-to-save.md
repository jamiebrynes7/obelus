---
# obelus-io6v
title: As a reviewer, I want Cmd+Enter or Ctrl+Enter to save the comment I'm typing
status: completed
type: feature
priority: normal
created_at: 2026-12-08T21:31:09Z
updated_at: 2026-12-08T21:36:26Z
---

With a comment box focused, Cmd+Enter or Ctrl+Enter saves the comment, as pressing Save does. Both chords, so a reviewer who has remapped Cmd and Ctrl gets it on either physical key.

- [x] Save on Cmd+Enter and Ctrl+Enter in a focused comment box
- [x] Tests for diff and doc comments

## Summary of Changes

The comment box carries an `AnnotationComment` key context and handles the input's secondary `Enter` by saving. gpui-component binds only `cmd-enter` to that on macOS, so `ctrl-enter` is bound to it under `AnnotationComment > Input`. A blank comment stays open. Saving, by key or by the Save button, now returns focus to the window, as discarding does.
