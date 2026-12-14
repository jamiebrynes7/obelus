---
# obelus-kmox
title: As a reviewer, I want to save a diff comment and reopen it to edit
status: completed
type: feature
priority: normal
created_at: 2026-12-02T11:51:40Z
updated_at: 2026-12-02T19:53:44Z
parent: obelus-255b
---

Raised in the end-to-end review of session ob-as7ec3 on 2026-12-02 (review of #47-#49).

Today a diff comment is live text from the moment it opens. It should work like a GitHub review comment: open a comment on the selected lines, write it, then save it. A saved comment shows as finished, and can be reopened to edit it.

Applies to doc comments too, when obelus-07ln lands.

## Acceptance
- [x] A new comment has a save action; until it is saved it reads as a draft
- [x] A saved comment reads as finished and can be reopened to edit
- [x] Only saved comments are sent with the decision, or a draft blocks deciding (settle which)

## Summary of Changes

Settled with the user: both. Only saved comments are sent, and choosing a verdict while a comment holds unsaved work does not decide; it scrolls to that comment and focuses it. A brand-new comment left blank does not block and is dropped.

- `AnnotationDraft` gains a private `CommentStage` (`Unsaved { last_saved }` / `Saved`); the textarea stays the single source of the text. `save`, `edit` and `cancel` (returning `Cancelled::{Nothing, Discard, Restore}`) drive it.
- `DecisionDraft::begin_sending` returns `Result<Ruling, Unsendable>`; `Unsendable::UnsavedAnnotation(id)` makes `QueueWindow::decide` reveal the comment (`DiffState::scroll_to_line` + focus).
- An unsaved card shows an "Unsaved" badge with Cancel and Save; a saved card is built from the same `finished_annotation` as recorded annotations, with Edit and Remove.
- Spec content-pane bullet updated; UI scenarios save the first comment so both states render.
- Follow-ups: obelus-54lz (blank Save feedback), obelus-fj3v (scroll-reveal test), obelus-pwh0 (annotation identity).
