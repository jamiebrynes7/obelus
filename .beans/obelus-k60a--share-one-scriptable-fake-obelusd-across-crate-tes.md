---
# obelus-k60a
title: Share one scriptable fake obelusd across crate tests
status: todo
type: task
created_at: 2026-12-02T20:00:32Z
updated_at: 2026-12-02T20:00:32Z
---

Spawned by obelus-fvfc (ontological review, entrenched finding).

Three hand-written wire-level fakes each speak the line-JSON handshake: `ScriptedDaemon` in crates/obelus/tests/cli/support.rs, `fake_daemon` in crates/obelus-client/src/lib.rs tests, and `DecideHoldingDaemon` in crates/obelus-app/tests/decide_session.rs. The next handshake or protocol change has to update all three.

- [ ] Put one scriptable fake next to TestDaemon (obelusd::test_support) or in obelus_protocol::test_support and move the three users onto it
- [ ] Have it fail the test on unexpected requests or a panicked connection thread instead of swallowing them on detached threads (code review suggestion on obelus-fvfc)
