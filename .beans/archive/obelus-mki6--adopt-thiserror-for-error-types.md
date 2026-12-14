---
# obelus-mki6
title: Adopt thiserror for error types
status: completed
type: task
priority: low
created_at: 2026-11-29T12:17:56Z
updated_at: 2026-11-29T12:48:17Z
parent: obelus-255b
---

Six hand-written error types (StartError, ClientError, Failure, HomeError, InvalidSessionId, InvalidTitle, VersionMismatch) carry boilerplate Display/source impls. Raised in user review of obelus-c3u2. Replace with thiserror derives; behaviour and messages unchanged.

## Summary of Changes

Replaced the hand-written Display/Error impls on StartError, ClientError, Failure, HomeError, InvalidSessionId, InvalidTitle and VersionMismatch with thiserror 2 derives (and Failure's From<ClientError> with #[from]). Cause-carrying fields are marked #[source] explicitly. Messages and source() relationships are unchanged: pinning tests written against the old impls passed before and after the switch, then were removed because they only restated the #[error] attributes; user-facing messages stay covered by the CLI integration tests. Failure now implements std::error::Error (Daemon is transparent).
