---
# obelus-qrus
title: Share the in-process obelusd test harness
status: completed
type: task
priority: low
created_at: 2026-11-29T12:17:56Z
updated_at: 2026-11-29T14:05:33Z
parent: obelus-255b
---

TestDaemon (crates/obelus/tests/support) and RunningDaemon (crates/obelusd/tests/connection.rs) duplicate the runtime-enter/start/spawn code. Expose one harness from obelusd (e.g. a test-support feature). From code review of obelus-c3u2.

Also: the CLI test helpers hardcode file names under <root> ("sessions", "obelusd.sock" in crates/obelus/tests/annotate.rs and tests/support/mod.rs). A shared harness can derive them from Home and obelusd instead. Raised in the ontology review of obelus-qsu4.

## Summary of Changes

One in-process daemon harness, obelusd::test_support::TestDaemon (src/test_support/), behind a test-support feature (tempfile optional); obelusd enables it for its own tests via a self dev-dependency and obelus on its dev-dependency. RunningDaemon and the CLI's copy are gone. Test paths come from Home::socket() and store::{sessions_dir, session_dir}, which the store now shares; session.json/content.md stay literal in tests as on-disk contract assertions. root() is a path and home() a Home throughout; the daemon's runtime now drops before its temp root. Follow-up: obelus-mw8a.
