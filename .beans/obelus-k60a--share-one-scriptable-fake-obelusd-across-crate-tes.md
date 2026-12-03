---
# obelus-k60a
title: Share one scriptable fake obelusd across crate tests
status: completed
type: task
priority: normal
created_at: 2026-12-02T20:00:32Z
updated_at: 2026-12-03T10:04:48Z
---

Spawned by obelus-fvfc (ontological review, entrenched finding).

Three hand-written wire-level fakes each speak the line-JSON handshake: `ScriptedDaemon` in crates/obelus/tests/cli/support.rs, `fake_daemon` in crates/obelus-client/src/lib.rs tests, and `DecideHoldingDaemon` in crates/obelus-app/tests/decide_session.rs. The next handshake or protocol change has to update all three.

- [x] Put one scriptable fake next to TestDaemon (obelusd::test_support) or in obelus_protocol::test_support and move the three users onto it
- [x] Have it fail the test on unexpected requests or a panicked connection thread instead of swallowing them on detached threads (code review suggestion on obelus-fvfc)

## Summary of Changes

One scriptable fake, `obelusd::test_support::ScriptedDaemon`, now sits next to `TestDaemon`. It binds a socket in a temporary obelus home and runs a script per accepted connection over a `ScriptedConnection` that speaks the protocol's types (`greet`, `answer_hello`, `next_request`, `reply`, `send`, `wait_for_the_client_to_leave`).

- The CLI's `ScriptedDaemon`, obelus-client's `fake_daemon`/`daemon_answering_hello` and obelus-app's `DecideHoldingDaemon` wire handling are gone. CLI-only scripts live in the CLI test support as functions over `serve`, and the version-mismatch tests send a typed `DaemonHello` rather than hand-written JSON. Client unit tests connect via `Client::connect_with_options` rather than the private handshake over a socket pair.
- Each connection's script runs under `catch_unwind`; a panic (unexpected request, unparsable message, client gone mid-script) is recorded, and dropping the daemon fails the test. `finish` waits for a client, stops accepting, joins every connection, then checks. `Drop` also stops accepting first, so no connection runs an unchecked script after the check. Every read is bounded by a 10s deadline.
- Self-tests pin the panic, unexpected-message and clean paths.

Follow-ups: obelus-xo5g (pre-existing restart flake seen during validation), and a bean deciding whether the fake belongs in obelus_protocol::test_support.
