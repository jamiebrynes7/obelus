---
# obelus-dxt6
title: Share protocol test fixtures behind a test-support feature
status: completed
type: task
priority: normal
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-30T09:48:37Z
parent: obelus-255b
---

Hand-built `Filing`/`NewSession`/`SessionSummary` values are duplicated across protocol, store, client, CLI and app tests; review and decision types will multiply that.

## Acceptance criteria

- [x] `obelus-protocol` has a `test-support` feature exposing fixture builders
- [x] Existing duplicated builders in tests use them

## Summary of Changes

`obelus-protocol` gains a `test-support` feature and `test_support` module (wired like obelusd's: self dev-dependency for its own unit tests) with `annotate_filing`, `annotate_session`, `MARKDOWN_SNAPSHOT`, `session_id`, `metadata` and `summary`. Builders are named for the annotate subject so review/diff fixtures can sit alongside them. Hand-built Filing/NewSession/SessionMetadata/SessionSummary/SessionId values in protocol, obelusd store and integration tests, client, CLI and app tests now use them; wire-shape and golden-record tests still pin literal JSON.
