---
# obelus-7a4y
title: Share the drive-the-app helpers between obelus-app tests and ui-scenarios
status: todo
type: task
priority: low
created_at: 2026-12-01T10:13:31Z
updated_at: 2026-12-01T10:13:31Z
parent: obelus-2au4
---

Spawned by obelus-utsx (ontological review).

RECONNECT_INTERVAL, UI_DEADLINE, UI_POLL, start_app and wait_until are copied in tests/queue_window.rs, tests/markdown_doc.rs, tests/review_diff.rs and (as the Harness struct) examples/ui-scenarios/harness.rs. The spec says scenario waiting uses the same deadline-and-poll semantics as the tests; with four copies that contract can drift silently.

Obstacle: the tests use TestAppContext and panic; the example uses HeadlessAppContext and returns Err.

## Todo
- [ ] Decide: one shared module generic over the context, or move the tests onto Harness
- [ ] Remove the duplicated constants and poll loops
