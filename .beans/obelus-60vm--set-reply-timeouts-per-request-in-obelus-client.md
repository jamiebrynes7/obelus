---
# obelus-60vm
title: Set reply timeouts per request in obelus-client
status: completed
type: task
priority: normal
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-30T09:24:29Z
parent: obelus-255b
---

Every read uses a fixed 30s `REPLY_TIMEOUT`, so a held `wait` would fail after 30s.

## Acceptance criteria

- [x] Ordinary requests keep a bounded reply timeout
- [x] A request can be made with no timeout or a caller-chosen one (for `wait --timeout`)
- [x] Test: a reply slower than the default timeout is still received when the request opts out

## Summary of Changes

- obelus-client: replaced the fixed `REPLY_TIMEOUT` with a per-request `ReplyTimeout { After(Duration), Never }`. Ordinary requests and the handshake use the default (30s); `request_within` takes `Never` or a caller-chosen bound for the coming `wait`.
- The timeout is applied to the socket before sending and recorded on the `Client`, so the read-error classification always matches the timeout in force. It is not set per read: on macOS setsockopt on a socket whose peer closed fails with EINVAL, which turned an event-stream disconnect into a `Connection` error.
- `ClientError::TimedOut` now carries the duration that applied.
- Unit tests against a fake daemon over `UnixStream::pair` with a 50ms default: an ordinary request times out, `Never` and a longer caller-chosen bound receive a 500ms reply, and an event stream stays open past the default.
