---
# obelus-3r03
title: Fix flaky an_oversized_hello_is_rejected_and_closed
status: todo
type: bug
created_at: 2026-12-02T08:48:07Z
updated_at: 2026-12-02T08:48:07Z
parent: obelus-255b
---

Seen once while validating obelus-lsb7: `crates/obelusd/tests/connection.rs` `an_oversized_hello_is_rejected_and_closed` panicked at connection.rs:35 (the `writeln!(...).unwrap()` in `RawConnection::exchange`); three reruns passed. Likely the daemon rejects and closes before the oversized write finishes, so the write fails with a broken pipe / reset.

- [ ] Reproduce (loop the test) and confirm the failing write's error kind
- [ ] Make the test tolerate the daemon closing mid-write, while still asserting the rejection is sent and the connection closes
