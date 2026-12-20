---
# obelus-wbsz
title: Move the per-case review model into obelus-core with draft text in the domain
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:57Z
updated_at: 2026-12-20T10:20:13Z
parent: obelus-04d3
blocked_by:
    - obelus-be0l
    - obelus-0gep
---

Audit §8, second half: move the per-case review model out of `QueueWindow` (by then `DocketWindow`) into obelus-core, with draft text per **option (a)**. The draft becomes a plain value, unit-testable with `#[test]` and no window.

## Scope

- **`obelus-core::case/`** (`session/` in the audit; named after the case rename if it has landed, else `session/`, renamed by that task) holds:
  - `OpenSession`'s load state (today's `content/open_session.rs`)
  - `RulingDraft` (renamed from `DecisionDraft` by its own task) and `AnnotationDraft`
  - the anchors: `DraftAnchor`, the line and doc anchors, location formatting (split out of `ui/annotation.rs`, which is 1153 lines)
  - the "decidable case" and "advance to the next pending case when one is decided" rules
  - the `last_seen_pending_order` / `last_seen_decided_ids` following state
- **Option (a) for draft text:**
  - `AnnotationDraft.comment` and `RulingDraft.overall_comment` become `String`.
  - `new`, `annotate`, `type_comment`, `save`, `cancel`, `is_blank`, `holds_unsaved_work`, `has_overall_comment` and `begin_sending` take no `cx`. `begin_sending` returns `Result<Ruling, Unsendable>`.
  - `cancel` restores the model's text itself.
  - The `cx: &App` parameter on eight `AnnotationDraft` methods goes, as do `Context<QueueWindow>` on `new` / `annotate` / `begin_sending` and the `pub comment: Entity<..>` field.
- **`ui/draft_editors.rs`:** `DraftEditors` owns the `Entity<TextareaState>`s (overall comment plus one per `AnnotationId`). It is built with `DraftEditors::new(&draft, window, cx)`.
  - **editor → model:** on `InputEvent::Change`.
  - **model → editor:** `resync(&draft, ..)` after a change the editor did not cause. Today that is only `Cancelled::Restore` (`ui/window.rs:950`). Guard it with an equality or revision check so it can neither loop through `Change` nor overwrite typing.
- **Editor lifetime:** editors exist only for the case on screen and are rebuilt from the model when the reviewer switches back, so the cursor position and undo history are lost on a switch. If that turns out to matter, keep a `DraftEditors` per case beside the draft instead; check with the user.
- **Window code:** add `decidable_draft_mut()`. This replaces the 7 copies of the "decidable case, then `drafts.get_mut`" lookup.
- **obelus-f4v0** (non-sent per-case state such as `overall_comment_revealed` and `ReviewedFiles` living under the draft) fits here: a per-case holder that owns the `RulingDraft` and the non-sent state. Do it in this task, or record on obelus-f4v0 why not.

## Acceptance criteria

- [ ] `RulingDraft` and `AnnotationDraft` live in obelus-core with `String` text and no gpui types.
- [ ] Plain `#[test]`s cover draft creation, annotate, type, save, cancel/restore, blank/unsaved and `begin_sending`.
- [ ] `DraftEditors::new` / `resync` own every textarea; a test shows that a resync does not overwrite typing or loop.
- [ ] The decidable and next-pending-case rules are obelus-core methods with unit tests; the window tests that only exercised them move to unit tests.
- [ ] obelus-f4v0 is completed or annotated.
- [ ] Validation passes, and UI scenarios render unchanged.


## Related beans

obelus-f4v0 (per-case holder), obelus-0gep (RulingDraft name).
