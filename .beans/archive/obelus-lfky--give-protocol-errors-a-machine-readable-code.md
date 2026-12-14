---
# obelus-lfky
title: Give protocol errors a machine-readable code
status: completed
type: task
priority: normal
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-30T12:32:41Z
parent: obelus-255b
---

`Response::Error { message }` is free text. Make it `Error { code, message }` so clients (notably the GUI's decide) can tell outcomes apart.

## Acceptance criteria

- [x] Codes at least: `unknown_session`, `already_decided`, `malformed_request`, `request_too_large`, `storage`
- [x] Wire-shape test for the error response
- [x] `ClientError::Rejected` exposes the code
- [x] `PROTOCOL_VERSION` decision recorded (nothing shipped yet, so no bump needed)

## Summary of Changes

- `ErrorCode` (unknown_session, already_decided, malformed_request, request_too_large, storage) in obelus-protocol, carried by both `Response::Error` and `DaemonHello::Error` as `{type: error, code, message}`.
- obelusd codes every rejection: `QueueError` maps exhaustively (UnknownSession / Storage); read and parse failures map to malformed_request / request_too_large, for the hello too.
- `ClientError::Rejected { code, message }` passes the code through from both handshake and request paths.
- Tests: wire shape of the error response and hello error, every code's wire name (exhaustive match), client Rejected carries the code, handler's storage mapping, daemon integration tests assert codes.
- PROTOCOL_VERSION decision recorded in the spec: no bump for introducing `code` (nothing shipped); adding a code later bumps it, since clients cannot decode unknown codes.
- `already_decided` has no producer until decide lands.
- Follow-up: obelus-qvx5 (daemon-detected request_too_large should exit 1 in the CLI).
