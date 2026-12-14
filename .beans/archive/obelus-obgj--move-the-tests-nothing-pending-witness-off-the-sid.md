---
# obelus-obgj
title: Move the tests' nothing-pending witness off the sidebar's empty-queue notice
status: completed
type: task
priority: normal
created_at: 2026-12-09T16:59:13Z
updated_at: 2026-12-09T17:34:55Z
parent: obelus-fww2
blocking:
    - obelus-9lvt
---

Spawned by obelus-e9bd's ontological review. About fifteen integration tests use the sidebar's `empty-queue` notice (sidebar.rs) as their general 'nothing is pending' signal: tests/decide_session.rs, done_view.rs, find.rs, image_lightbox.rs, comment_on_doc.rs, comment_on_diff.rs and queue_window.rs (`shown(window, "empty-queue")`). obelus-9lvt removes that notice, so they would all fail. Switch them to the main pane's `nothing-to-review` state (added by obelus-e9bd), which shows only in the Pending view with obelusd connected and nothing pending.

- [x] Replace each `empty-queue` wait used as the nothing-pending signal with `nothing-to-review`, keeping the ones that check the sidebar notice itself until obelus-9lvt drops it

## Summary of Changes

Swapped the integration tests' nothing-pending wait from the sidebar's `empty-queue` notice to the main pane's `nothing-to-review` state across decide_session, done_view, find, image_lightbox, comment_on_doc, comment_on_diff and queue_window. `nothing-to-review` implies everything `empty-queue` did plus no open session, so no wait can pass earlier than before. Waits for the state itself now read "nothing to review is shown", and decide_session drops its `!decision-actions` conjunct, which the new witness already implies. queue_window keeps its two `empty-queue` checks of the sidebar notice itself (the empty-queue test and the disconnected negative) for obelus-9lvt to drop.
