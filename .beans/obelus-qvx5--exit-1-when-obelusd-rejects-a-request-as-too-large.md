---
# obelus-qvx5
title: Exit 1 when obelusd rejects a request as too large
status: todo
type: task
priority: normal
created_at: 2026-11-30T12:30:56Z
updated_at: 2026-11-30T12:32:21Z
parent: obelus-255b
---

Spawned by obelus-lfky's ontology review.

"Request too large" now has two spellings: `ClientError::RequestTooLarge { bytes }` (the client's pre-check) and `ClientError::Rejected { code: ErrorCode::RequestTooLarge, .. }` (the daemon's verdict). `crates/obelus/src/failure.rs` maps only the first to `Usage` (exit 1); the second falls through to `Daemon` (exit 2). The spec says an oversized request exits 1. Unreachable today because both checks share `MAX_REQUEST_BYTES`, but they diverge under version skew if the limit ever changes.

## Acceptance criteria

- [ ] `Failure::from` maps `Rejected { code: RequestTooLarge, .. }` to `Usage`
- [ ] Test covering the daemon-detected case
