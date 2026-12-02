---
# obelus-8htd
title: Expose the hello size limit to obelusd connection tests
status: todo
type: task
priority: low
created_at: 2026-12-02T08:59:02Z
updated_at: 2026-12-02T08:59:56Z
parent: obelus-255b
---

Spawned by obelus-3r03's review. The daemon's hello limit is the private `MAX_HELLO_BYTES = 1024` (crates/obelusd/src/connection/mod.rs), while `an_oversized_hello_is_rejected_and_closed` hard-codes 4096 bytes and only checks `starts_with("hello exceeds")`. Raising the limit to 4096 or more would leave the daemon waiting for a newline the test never sends, so the test would block for REPLY_TIMEOUT and fail with a read timeout that doesn't point at the limit. The request-limit test uses the public `MAX_REQUEST_BYTES` and asserts the full message.

- [ ] Make the hello limit visible to tests (e.g. alongside `MAX_REQUEST_BYTES` in obelus_protocol, or via obelusd::test_support)
- [ ] Size the oversized hello from it and assert the full rejection message
