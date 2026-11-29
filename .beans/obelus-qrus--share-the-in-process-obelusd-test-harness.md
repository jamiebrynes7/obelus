---
# obelus-qrus
title: Share the in-process obelusd test harness
status: todo
type: task
priority: low
created_at: 2026-11-29T12:17:56Z
updated_at: 2026-11-29T12:17:56Z
parent: obelus-255b
---

TestDaemon (crates/obelus/tests/support) and RunningDaemon (crates/obelusd/tests/connection.rs) duplicate the runtime-enter/start/spawn code. Expose one harness from obelusd (e.g. a test-support feature). From code review of obelus-c3u2.
