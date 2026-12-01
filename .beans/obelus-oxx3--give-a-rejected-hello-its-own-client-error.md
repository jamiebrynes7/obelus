---
# obelus-oxx3
title: Give a rejected hello its own client error
status: todo
type: task
created_at: 2026-12-01T10:11:36Z
updated_at: 2026-12-01T10:11:36Z
---

Spawned by obelus-qvx5's ontology and code review.

`obelus-client` turns a daemon's hello rejection (`DaemonHello::Error`, `crates/obelus-client/src/lib.rs:85`) into the same `ClientError::Rejected { code, message }` it uses for request rejections. The daemon answers an oversized hello with `request_too_large` (spec: 1 KiB hello limit). Since obelus-qvx5, `crates/obelus/src/failure.rs` maps `Rejected { code: RequestTooLarge }` to `Usage` (exit 1). But the CLI builds the hello itself, so an oversized hello is a client/daemon mismatch, and the spec says that exits 2. Unreachable today because the hello is a few bytes.

## Acceptance criteria

- [ ] A hello rejection surfaces as a distinct `ClientError` variant (e.g. `HandshakeRejected`), so `Rejected` means only a verdict on a request
- [ ] `Failure::from` maps the hello rejection to `Daemon` (exit 2)
- [ ] Test covering an oversized-hello rejection's exit code
