---
# obelus-dxt6
title: Share protocol test fixtures behind a test-support feature
status: todo
type: task
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-29T18:32:30Z
parent: obelus-255b
---

Hand-built `Filing`/`NewSession`/`SessionSummary` values are duplicated across protocol, store, client, CLI and app tests; review and decision types will multiply that.

## Acceptance criteria

- [ ] `obelus-protocol` has a `test-support` feature exposing fixture builders
- [ ] Existing duplicated builders in tests use them
