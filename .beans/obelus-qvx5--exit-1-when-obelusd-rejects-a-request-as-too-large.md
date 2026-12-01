---
# obelus-qvx5
title: Exit 1 when obelusd rejects a request as too large
status: completed
type: task
priority: normal
created_at: 2026-11-30T12:30:56Z
updated_at: 2026-12-01T10:11:43Z
parent: obelus-255b
---

Spawned by obelus-lfky's ontology review.

"Request too large" now has two spellings: `ClientError::RequestTooLarge { bytes }` (the client's pre-check) and `ClientError::Rejected { code: ErrorCode::RequestTooLarge, .. }` (the daemon's verdict). `crates/obelus/src/failure.rs` maps only the first to `Usage` (exit 1); the second falls through to `Daemon` (exit 2). The spec says an oversized request exits 1. Unreachable today because both checks share `MAX_REQUEST_BYTES`, but they diverge under version skew if the limit ever changes.

## Acceptance criteria

- [x] `Failure::from` maps `Rejected { code: RequestTooLarge, .. }` to `Usage`
- [x] Test covering the daemon-detected case

## Summary of Changes

`Failure::from` in `crates/obelus/src/failure.rs` now maps `ClientError::Rejected { code: ErrorCode::RequestTooLarge, .. }` to `Usage` (exit 1), the same as the client's own `RequestTooLarge` pre-check, so an oversized request exits 1 whichever side catches it. Unit tests cover both too-large cases and confirm that any other rejection still exits 2.

Follow-up: obelus-oxx3. An oversized hello also comes back as `Rejected { RequestTooLarge }` and should exit 2.
