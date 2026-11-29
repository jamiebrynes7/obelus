---
# obelus-3dt1
title: Strengthen the app's never-starts-a-daemon test
status: todo
type: task
priority: low
created_at: 2026-11-29T17:39:33Z
updated_at: 2026-11-29T17:39:33Z
parent: obelus-255b
---

tests/queue_window.rs never_starts_a_daemon_of_its_own only checks that no socket appears at the path passed to start. A regression that spawned obelusd via Home::from_env or PATH would not be caught. Make the test fail on such a regression (for example, point OBELUS_HOME at the temp dir in a subprocess and check that no lock or socket appears). Spawned by obelus-pr7y.
