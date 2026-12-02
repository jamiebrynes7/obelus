---
# obelus-3ss9
title: Use one word for the open session and for the subscribe reply in the spec
status: todo
type: task
created_at: 2026-12-02T20:26:37Z
updated_at: 2026-12-02T20:26:37Z
---

Spawned by obelus-9miu (ontological review, Entrenched).

- The GUI section says "the selected session" (Content pane bullet) where the code and the rest of the section say "open" (`OpenSession`, `open_id`). "Selected" already means line selections in the diff, both in the spec and in `ui/diff.rs`.
- "Snapshot" means a session's captured content in the data model, but the `subscribe` section reuses it for the reply's list of summaries. The code calls that `LinkUpdate::Subscribed` / `queue.replace`.

## Acceptance criteria
- [ ] The GUI section uses "open" for the session shown in the content pane
- [ ] The subscribe section's reply is no longer called a snapshot, or the second meaning is renamed throughout
