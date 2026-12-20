---
# obelus-qbeb
title: Share test support in obelus-diff, obelusd and CLI tests
status: todo
type: task
priority: normal
created_at: 2026-12-20T10:19:56Z
updated_at: 2026-12-20T10:20:13Z
parent: obelus-04d3
blocked_by:
    - obelus-s0e1
---

Audit §5, Part 3 step 1. Test-support duplication in obelus-diff, obelusd and the CLI.

## Scope

- **obelus-diff:** one `tests/support.rs` (or a `test_support` module) holding:
  - "settle and draw", copied 4 times
  - the `Host: Render` struct, 5 near-identical copies
  - record-events, inlined 4 times despite `review_tests.rs:14`

  This mirrors what obelus-app did in `4601d5c`.
- **obelusd tests:**
  - The three line-JSON-over-UnixStream clients (`RawConnection`, `ScriptedConnection` and the test `Client`) become one.
  - `connect(&daemon)` (65 calls) and `.handshake()` (63 calls) in `tests/connection.rs` fold into one helper that connects and handshakes.
  - The test `Store::open(Arc::new(Instance::claim(..)))` appears 3 times; share it.
  - The hard-coded `".staging-"`, `"session.json"` and `"decision.json"` in tests use `STAGING_PREFIX` / `RECORD_FILE_NAME`.
- **CLI tests:**
  - Build the `obelus` binary `Command` in one place (5 copies today).
  - `const PATCH` (`tests/cli/review.rs:10`) becomes `test_support::PATCH_SNAPSHOT`.
  - `LONGER_THAN_A_POLL` / `SHORTER_THAN_THE_RESTART_GRACE` (`tests/cli/wait.rs:18-22`) are derived from the real constants in `commands/wait.rs:10-14`.
- **protocol `test_support`:**
  - `jpeg_header` / `webp_header` move into protocol's own tests.
  - `PATCH_SNAPSHOT_DIFF_STAT` goes private.
  - `session_url.rs:46`'s private `fn id` reuses `test_support::session_id`.
- **Shared `panic_message`:** obelusd `main.rs:97`, `scripted_daemon.rs:161` and ui-scenarios each have a copy; share one.

## Acceptance criteria

- [ ] obelus-diff tests share one Host, one draw and one record-events helper.
- [ ] obelusd tests have one raw protocol client and one connect-and-handshake helper.
- [ ] CLI tests build the binary in one place, and their timing constants come from production constants.
- [ ] No test hard-codes a store file name or staging prefix.
- [ ] Ratchet `ignores:` entries for fixed files are deleted.
- [ ] Validation passes.


## Related beans

obelus-m9dp (completed) kept ScriptedDaemon in obelusd::test_support; this task does not move it.
