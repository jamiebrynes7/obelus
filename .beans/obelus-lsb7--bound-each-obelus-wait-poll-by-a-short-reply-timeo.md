---
# obelus-lsb7
title: Bound each obelus wait poll by a short reply timeout
status: completed
type: task
priority: normal
created_at: 2026-12-01T11:52:01Z
updated_at: 2026-12-02T08:49:52Z
parent: obelus-255b
---

Follow-up from obelus-p62k code review. Each `obelus wait` poll runs `Client::connect` and `decision` under obelus-client's 30s `DEFAULT_REPLY_TIMEOUT`. Against a daemon that accepts connections but never answers, `--timeout 0` can take about 60s (handshake plus request) before exiting 2. The spec (Protocol) expects every request to have a prompt reply under "the same short timeout".

- [x] Give `decision` polls a short reply timeout of a few seconds, capped at the time left before the `--timeout` deadline (floored at 1s, decided with the user: the last poll runs at the deadline, and `--timeout 0` has no time left)
- [x] Add a CLI test against a scripted daemon that accepts the connection and never replies, asserting exit 2 within the bound

## Summary of Changes

- obelus-client: `Client::connect_with_default_reply_timeout(socket, default_reply_timeout)` sets the reply bound used for the handshake and every later request on the connection; `connect` keeps the 30s default. The private per-request `request_within`, which had no production caller, is gone so the client has one place a bound is chosen.
- obelus wait: each poll connects with `poll_reply_timeout`: the time left before the `--timeout` deadline clamped to [1s, 5s], or 5s with no deadline. The bound is per reply, so one poll (handshake + decision) can take up to twice it. A reply timeout exits 2.
- Tests: unit tests for the clamp; CLI tests against scripted daemons that never answer the hello, and that answer it but never answer `decision`, each exiting 2 well within the 5s ceiling.
- Follow-ups: obelus-e8a9 (reconcile the 30s default with the 5s poll ceiling against the spec's single short timeout), obelus-3r03 (flaky obelusd oversized-hello test seen during validation).
