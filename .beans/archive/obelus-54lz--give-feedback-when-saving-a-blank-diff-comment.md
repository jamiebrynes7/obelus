---
# obelus-54lz
title: Give feedback when saving a blank diff comment
status: completed
type: task
priority: normal
created_at: 2026-12-02T19:53:36Z
updated_at: 2026-12-03T10:28:22Z
parent: obelus-255b
---

Deferred from obelus-kmox code review. Save on a blank comment (new, or reopened and cleared) does nothing and the button stays enabled. Decide: disable Save while blank, or treat saving a blank reopened comment as removing it. Add a test.

## Summary of Changes

Settled with the user: disable Save while the comment is blank. Deleting a reopened comment stays Cancel, then Remove.

- `AnnotationDraft::can_save` (unsaved and not blank, where whitespace-only counts as blank) is now the only save rule. `save()` uses it as its guard, and `AnnotationCard::can_save` uses it to disable the Save button.
- Tests: Save is disabled on a blank new comment and saves once text is typed. Save is disabled on a reopened comment once it is cleared.
- New UI scenario `diff-blank-comment` shows an empty comment box with Save disabled.
