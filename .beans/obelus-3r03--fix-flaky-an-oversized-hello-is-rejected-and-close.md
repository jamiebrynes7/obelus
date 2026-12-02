---
# obelus-3r03
title: Fix flaky an_oversized_hello_is_rejected_and_closed
status: completed
type: bug
priority: normal
created_at: 2026-12-02T08:48:07Z
updated_at: 2026-12-02T09:00:17Z
parent: obelus-255b
---

Seen once while validating obelus-lsb7: `crates/obelusd/tests/connection.rs` `an_oversized_hello_is_rejected_and_closed` panicked at connection.rs:35 (the `writeln!(...).unwrap()` in `RawConnection::exchange`); three reruns passed. Likely the daemon rejects and closes before the oversized write finishes, so the write fails with a broken pipe / reset.

- [x] Reproduce (loop the test) and confirm the failing write's error kind
- [x] Make the test tolerate the daemon closing mid-write, while still asserting the rejection is sent and the connection closes

## Summary of Changes

Root cause: `RawConnection::exchange` wrote with `writeln!`, which issues the body and the trailing newline as separate writes. For an oversized hello the daemon stops reading at `MAX_HELLO_BYTES` + 1, replies and closes without waiting for a newline, so the newline write could land on a closed peer. A probe that waits for the reply before writing the newline fails deterministically with `ErrorKind::BrokenPipe` (EPIPE). Looping the original test 1,500 times, including under 8-way parallel load, never reproduced it naturally, which matches a narrow scheduling window.

Fix (tests only, `crates/obelusd/tests/connection.rs`):
- The oversized-hello test now sends through the helper that already tolerates a mid-write close (used by the oversized-request test). That helper is now generic over the reply type and renamed `send_bytes` → `send_tolerating_close`, so the name says when to use it.
- `exchange` delegates to a new strict `exchange_bytes` that makes a single `write_all` and unwraps it. The non-UTF-8 test, which expects the connection to stay open, uses that helper.
- The test still asserts the `RequestTooLarge` rejection, its message, and that the connection closes.

Follow-up: obelus-8htd (size the oversized hello from the real limit).
