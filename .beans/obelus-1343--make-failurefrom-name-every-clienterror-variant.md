---
# obelus-1343
title: Make Failure::from name every ClientError variant
status: todo
type: task
created_at: 2026-12-02T11:20:57Z
updated_at: 2026-12-02T11:20:57Z
---

Spawned by obelus-oxx3's review.

`Failure::from` (`crates/obelus/src/failure.rs`) assigns exit 2 through a wildcard `other => Self::Daemon(other)`. `HandshakeRejected` gets its exit code that way, and only a unit test pins it. A new `ClientError` variant silently lands on exit 2 too.

## Acceptance criteria

- [ ] `Failure::from` has no wildcard arm, so every `ClientError` variant states its exit code and a new variant fails to compile until classified
