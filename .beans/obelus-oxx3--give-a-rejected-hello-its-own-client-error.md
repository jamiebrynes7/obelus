---
# obelus-oxx3
title: Give a rejected hello its own client error
status: completed
type: task
priority: normal
created_at: 2026-12-01T10:11:36Z
updated_at: 2026-12-02T11:20:57Z
---

Spawned by obelus-qvx5's ontology and code review.

`obelus-client` turns a daemon's hello rejection (`DaemonHello::Error`, `crates/obelus-client/src/lib.rs:85`) into the same `ClientError::Rejected { code, message }` it uses for request rejections. The daemon answers an oversized hello with `request_too_large` (spec: 1 KiB hello limit). Since obelus-qvx5, `crates/obelus/src/failure.rs` maps `Rejected { code: RequestTooLarge }` to `Usage` (exit 1). But the CLI builds the hello itself, so an oversized hello is a client/daemon mismatch, and the spec says that exits 2. Unreachable today because the hello is a few bytes.

## Acceptance criteria

- [x] A hello rejection surfaces as a distinct `ClientError` variant (e.g. `HandshakeRejected`), so `Rejected` means only a verdict on a request
- [x] `Failure::from` maps the hello rejection to `Daemon` (exit 2)
- [x] Test covering an oversized-hello rejection's exit code

## Summary of Changes

`obelus-client` now surfaces a daemon's `DaemonHello::Error` as `ClientError::HandshakeRejected`, and the request-rejection variant is renamed `RequestRejected`, so each names the exchange it rejects. `Failure::from` leaves `HandshakeRejected` on `Daemon` (exit 2) while an oversized request stays `Usage` (exit 1); unit tests pin both the client mapping and the exit code. The spec's error table gains a row for a rejected hello exiting 2. The fake daemon in the client tests now shares a `daemon_answering_hello` helper.
