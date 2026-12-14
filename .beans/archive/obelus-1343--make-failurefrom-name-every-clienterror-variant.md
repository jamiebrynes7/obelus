---
# obelus-1343
title: Make Failure::from name every ClientError variant
status: completed
type: task
priority: normal
created_at: 2026-12-02T11:20:57Z
updated_at: 2026-12-02T19:42:41Z
---

Spawned by obelus-oxx3's review.

`Failure::from` (`crates/obelus/src/failure.rs`) assigns exit 2 through a wildcard `other => Self::Daemon(other)`. `HandshakeRejected` gets its exit code that way, and only a unit test pins it. A new `ClientError` variant silently lands on exit 2 too.

## Acceptance criteria

- [x] `Failure::from` has no wildcard arm, so every `ClientError` variant states its exit code and a new variant fails to compile until classified

## Summary of Changes

`Failure::from` now lists every `ClientError` variant explicitly instead of ending in `other => Self::Daemon(other)`, so a new variant fails to compile until someone gives it an exit code. The `RequestRejected` arm that falls back to Daemon also lists each `ErrorCode` by name, which closes the same gap one level down. No variant changes exit code; the mapping matches the spec's error-handling table.
