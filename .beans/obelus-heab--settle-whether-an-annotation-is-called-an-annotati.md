---
# obelus-heab
title: Settle whether an annotation is called an annotation or a comment
status: todo
type: task
priority: low
created_at: 2026-12-09T15:42:41Z
updated_at: 2026-12-20T10:20:32Z
parent: obelus-255b
---

Spawned by obelus-z2x1's ontological review (pre-existing).

The decision JSON and the spec call each anchored remark an annotation, while the app and docs/specs/2026-12-08-comments-column.md call them comments (Comments column). `comment` is also both an annotation's text and the decision's overall comment.

- [ ] Decide which word names the anchored remark and which the overall comment, and align the app's labels, the spec and the agent-facing skills


## Settled (2026-12-20)

The user chose **annotation** for the anchored record. Its text is its comment, the overall comment stays the ruling's `comment`, and UI copy says annotations too (the "Comments" column becomes "Annotations"). The rule is recorded in `docs/vocabulary.md` by obelus-s0e1, and the change is obelus-gkbm under epic obelus-04d3.
