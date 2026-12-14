---
# obelus-nkbm
title: Stop the notification smoke script depending on exact log wording
status: completed
type: task
priority: normal
created_at: 2026-12-08T21:14:13Z
updated_at: 2026-12-13T16:26:25Z
---

Spawned by obelus-xz6e's ontology review (pre-existing). `scripts/smoke/notifications.sh` asserts on obelusd's log text ("posted a notification session=… authorization=…", and with --click "opened a session url session=… url=…"). Rewording a log message silently breaks the smoke check, and nothing in `nix flake check` notices.

## Acceptance criteria

- [x] The strings the smoke script waits for are pinned on the Rust side (shared constants or a test asserting the logged shape), so a rewording fails a flake check

## Summary of Changes

- obelusd's fmt subscriber is now built in one place, `obelusd::log_subscriber`, which both `install_logger` and the new `test_support::CapturedLog`/`logged_by` use, so tests assert on the production line format.
- `log_post_outcome` and `log_open_outcome` are extracted so unit tests can drive them; tests assert the exact substrings the smoke script greps (`posted a notification session=… authorization=authorized`, `failed to post a notification session=… `, `opened a session url session=… url=…`).
- Process tests run the real binary and pin `listening socket=` and `cannot start obelusd`.
- The binary's panic-log test now uses `CapturedLog` rather than its own buffer.
