---
# obelus-c7sb
title: Reject a decision whose annotation anchors do not match the session's subject
status: completed
type: task
priority: normal
created_at: 2026-12-04T21:46:09Z
updated_at: 2026-12-05T12:01:02Z
---

Spawned by obelus-ph8c (ontological review, entrenched; existed before as side None/Some).

Whether an annotation belongs to a review or an annotate session is decided twice: by the session's `Subject` and by the annotation's `Anchor` variant (`File` vs `Diff`). Nothing ties them: `Store::decide` (crates/obelusd/src/store/mod.rs) accepts a review ruling with a `File` anchor, and the app then shows it unplaced.

- [x] `decide` rejects an anchor whose kind does not match the session's subject (`malformed_request`), or the spec states that they are independent

## Summary of Changes

Took the reject route. `Anchor::fit(&Subject)` in obelus-protocol pairs `File` with annotate and `Diff` with review, naming the misfit as `MisfittingAnchor` (whose messages sit beside `InvalidAnchor`'s, in the crate that owns the anchor fields). `Store::decide` refuses a ruling with any misfitting annotation as `StoreError::MisfittingAnchor`, after the already-decided check and before anything is written; the handler answers it as `malformed_request`. The spec states the rule. Tests that had decided a review ruling on an annotate session were realigned.

Loading does not re-check: a decision recorded before this change with a misfitting anchor still loads, and the app keeps showing such an annotation unplaced. These are local single-user stores, so that is the accepted handling for older records.
