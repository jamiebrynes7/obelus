---
# obelus-7bxe
title: Expose the sidebar row element id for a session in one place
status: completed
type: task
priority: low
created_at: 2026-12-01T10:13:31Z
updated_at: 2026-12-19T15:40:15Z
parent: obelus-2au4
---

Spawned by obelus-utsx (ontological review).

ui/sidebar.rs sets a session row's element id to SessionId::as_str(). Callers rebuild it by hand as ElementId::Name(id.as_str().to_owned().into()) in tests/markdown_doc.rs, examples/ui-scenarios/scenarios.rs and the producing-ui-evidence skill sample. If the sidebar namespaces row ids, every caller silently misses the row.

## Todo
- [x] Expose the mapping once (e.g. a row_id(&SessionId) -> ElementId behind test-support) and use it from tests and scenarios
- [x] Update the producing-ui-evidence skill sample

## Summary of Changes

Added `session_row_id(&SessionId) -> ElementId` in ui/sidebar.rs. The session row now takes its id from it, and it is re-exported as `obelus_app::test_support::session_row_id`. Every caller that rebuilt the id by hand now uses it: obelus-app tests, the ui-scenarios example, the window.rs unit test and the obelus CLI's decide_in_app test. The producing-ui-evidence skill sample uses it too, and the skill now says when to use `session_row_id` and when to use title-based `listed_row` (unifying those two is obelus-frbm).
