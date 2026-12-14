---
# obelus-m9dp
title: Decide whether ScriptedDaemon belongs in obelus_protocol::test_support
status: completed
type: task
priority: normal
created_at: 2026-12-03T10:04:48Z
updated_at: 2026-12-03T20:47:29Z
---

Spawned by obelus-k60a (ontological review, entrenched finding).

ScriptedDaemon (crates/obelusd/src/test_support/scripted_daemon.rs) imports nothing from obelusd — only obelus_protocol, serde, serde_json and tempfile. It is a wire-contract fake, unlike TestDaemon, which reaches into the store and Daemon. Living in obelusd::test_support means obelus-client's unit tests pull in obelusd (tokio, the store) for a protocol-level fake, and that module now holds two kinds of thing: real-daemon harnesses and protocol fakes.

- [ ] Decide: keep it beside TestDaemon (both daemons in one place) or move it to obelus_protocol::test_support (needs tempfile and serde_json as optional deps under its test-support feature)
- [x] If moving, move it and repoint the three users

## Summary of Changes

Decided to keep ScriptedDaemon in obelusd::test_support, beside TestDaemon; no code changes.

Moving it would have dropped no dependency edge: obelus-client still dev-depends on obelusd for TestDaemon (tests/subscribe.rs), and the other two users (obelus-app tests/decide_session.rs, obelus tests/cli/support.rs) import TestDaemon alongside ScriptedDaemon. The only gain would have been conceptual, at the cost of adding tempfile and serde_json as optional deps to obelus-protocol's test-support feature. The 'If moving' item is moot.
