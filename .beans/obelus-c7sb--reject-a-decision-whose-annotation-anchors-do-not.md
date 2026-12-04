---
# obelus-c7sb
title: Reject a decision whose annotation anchors do not match the session's subject
status: todo
type: task
created_at: 2026-12-04T21:46:09Z
updated_at: 2026-12-04T21:46:09Z
---

Spawned by obelus-ph8c (ontological review, entrenched; existed before as side None/Some).

Whether an annotation belongs to a review or an annotate session is decided twice: by the session's `Subject` and by the annotation's `Anchor` variant (`File` vs `Diff`). Nothing ties them: `Store::decide` (crates/obelusd/src/store/mod.rs) accepts a review ruling with a `File` anchor, and the app then shows it unplaced.

- [ ] `decide` rejects an anchor whose kind does not match the session's subject (`malformed_request`), or the spec states that they are independent
