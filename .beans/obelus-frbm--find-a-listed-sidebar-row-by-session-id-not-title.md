---
# obelus-frbm
title: Find a listed sidebar row by session id, not title
status: todo
type: task
priority: low
created_at: 2026-12-05T12:13:59Z
updated_at: 2026-12-05T12:13:59Z
---

Spawned by obelus-43gg (ontological review, entrenched).

obelus_app::test_support::listed_row(window, title) finds a sidebar row by its title, while scenarios and tests elsewhere find a row by its session id (ElementId::Name(id.as_str())). Titles are not unique; listed_row panics on duplicates, but the shared test-support API now endorses two keys for the same row. Resolve alongside obelus-7bxe (sidebar row element id in one place): have listed_row take a &SessionId, or keep title lookup with a stated reason.

- [ ] Pick one key for finding a listed row and use it from tests and scenarios
