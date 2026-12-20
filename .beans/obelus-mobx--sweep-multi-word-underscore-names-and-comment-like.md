---
# obelus-mobx
title: Sweep multi-word underscore names and comment-like names
status: todo
type: task
created_at: 2026-12-20T10:19:56Z
updated_at: 2026-12-20T10:19:56Z
parent: obelus-04d3
blocked_by:
    - obelus-s0e1
---

Audit §6, Part 3 step 2. `_`-prefixed names and names doing a comment's job. obelus-s0e1 adds the `underscore-name-one-word` rule (an `_`-prefixed let, field or param name must be a single word) with a ratchet `ignores:` list, and the code-style.md line saying that a long name is not a substitute for a comment.

## Scope

- **(a) Ignored results named as explanations.** Replace each with `.ok();` (or `let _ =` for a non-`Result`):
  - `obelus-app/src/main.rs:37`
  - `json_file.rs:47`
  - `ui/window.rs:1107`
  - `obelusd/src/notification_center.rs:191/212/232`
  - `test_support/scripted_daemon.rs:84`
  - `obelus-client/tests/subscribe.rs:19`
  - `obelusd/src/notifier.rs:196`

  The four `_undelivered_without_subscribers` sites in `obelusd/src/queue.rs` become one `fn announce(&self, Event)`.
- **One way to handle a failed `WeakEntity::update` in `ui/`.** Today there are four (`.is_err()` then return, `let _ignored…`, `tracing::warn!`, `.ok()`).
- **(b) Keep-alive subscriptions:**
  - The six `_keeps_…` / `_runs_…` fields in `ui/window.rs:70-75`, and the same pattern in `file_filter.rs`, `review_panes.rs`, `diff.rs`, `find_bar.rs` and `line_selection_gestures.rs`, become one `_subscriptions: Vec<Subscription>`, or `.detach()` where the owner lives as long as the app.
  - Delete `LineSelectionGestureFollowers` (`ui/line_selection_gestures.rs:26`).
  - `.detach()` the three `Option<Subscription>` fields on `ObelusApp` (`app.rs:33-35`) and delete the fields, ending the two-phase init.
  - Drop `Daemon._instance_held_while_listening` (`obelusd/src/daemon.rs:23`); `Store` already holds the same `Arc<Instance>`.
  - Rename `_router_the_center_holds_weakly` → `router`, `running_dropped_before_root` → `runtime`, and obelus-diff `state.rs:177` `_presentation` → `presentation_task`.
  - Leave untouched gpui `_task` fields and RAII guards.
- **(c) Names doing a comment's job:**
  - `wire_name_that_bumps_the_protocol_version_when_added` (`messages.rs:187`)
  - The `#[must_use = "…"]` on `ui/decision_draft.rs:99`; return a `Marked` enum.
  - `no_line_keeps_the_start_comment_lane()`; use `Option`.
  - `keep_focus_for_the_lightbox_to_return_to`, `body_claimed_by_finer_targets`, `SHARE_OF_THE_PANE_AT_MOST` and `render_so_the_decision_draft_exists`
  - `StagedByThisConnection` (`connection/handler.rs:13`)
- **Fully-silent no-op `Notifier` impls with `_` params** (`SilentNotifier` and three test notifiers) become default empty trait methods.

## Acceptance criteria

- [ ] No multi-word `_`-prefixed binding, field or parameter remains outside the rule's allowed shapes.
- [ ] Every file's entry is deleted from `underscore-name-one-word`'s `ignores:` list, and the list is empty or deleted.
- [ ] `ObelusApp` has no `Option<Subscription>` fields; `LineSelectionGestureFollowers` and `_instance_held_while_listening` are gone.
- [ ] obelusd's docket broadcasts through one `announce`.
- [ ] `ui/` handles a failed `WeakEntity::update` one way.
- [ ] The (c) names are replaced by types or shapes (`Marked`, `Option`) or by short names.
- [ ] Validation passes.
