---
# obelus-m9dp
title: Decide whether ScriptedDaemon belongs in obelus_protocol::test_support
status: todo
type: task
created_at: 2026-12-03T10:04:48Z
updated_at: 2026-12-03T10:04:48Z
---

Spawned by obelus-k60a (ontological review, entrenched finding).

ScriptedDaemon (crates/obelusd/src/test_support/scripted_daemon.rs) imports nothing from obelusd — only obelus_protocol, serde, serde_json and tempfile. It is a wire-contract fake, unlike TestDaemon, which reaches into the store and Daemon. Living in obelusd::test_support means obelus-client's unit tests pull in obelusd (tokio, the store) for a protocol-level fake, and that module now holds two kinds of thing: real-daemon harnesses and protocol fakes.

- [ ] Decide: keep it beside TestDaemon (both daemons in one place) or move it to obelus_protocol::test_support (needs tempfile and serde_json as optional deps under its test-support feature)
- [ ] If moving, move it and repoint the three users
