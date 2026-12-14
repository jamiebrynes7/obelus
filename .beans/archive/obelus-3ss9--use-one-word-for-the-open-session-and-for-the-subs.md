---
# obelus-3ss9
title: Use one word for the open session and for the subscribe reply in the spec
status: completed
type: task
priority: normal
created_at: 2026-12-02T20:26:37Z
updated_at: 2026-12-05T12:13:37Z
---

Spawned by obelus-9miu (ontological review, Entrenched).

- The GUI section says "the selected session" (Content pane bullet) where the code and the rest of the section say "open" (`OpenSession`, `open_id`). "Selected" already means line selections in the diff, both in the spec and in `ui/diff.rs`.
- "Snapshot" means a session's captured content in the data model, but the `subscribe` section reuses it for the reply's list of summaries. The code calls that `LinkUpdate::Subscribed` / `queue.replace`.

## Acceptance criteria
- [x] The GUI section uses "open" for the session shown in the content pane
- [x] The subscribe section's reply is no longer called a snapshot, or the second meaning is renamed throughout

## Summary of Changes

- Spec GUI section: the content pane shows the **open** session, matching `OpenSession`/`open_id` and freeing "selected" for diff line and file-tree selections.
- Spec subscribe section: the reply is the summaries "for its reply", and each change reaches a subscriber "in the reply or as an event". "Snapshot" now means only a session's captured content.
- Renamed the test names and the local that used "snapshot" for a subscribe reply or queue replacement (obelusd connection tests, app queue and link tests).
