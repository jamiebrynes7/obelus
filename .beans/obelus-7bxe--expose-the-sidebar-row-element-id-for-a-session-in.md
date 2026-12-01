---
# obelus-7bxe
title: Expose the sidebar row element id for a session in one place
status: todo
type: task
priority: low
created_at: 2026-12-01T10:13:31Z
updated_at: 2026-12-01T10:13:31Z
parent: obelus-2au4
---

Spawned by obelus-utsx (ontological review).

ui/sidebar.rs sets a session row's element id to SessionId::as_str(). Callers rebuild it by hand as ElementId::Name(id.as_str().to_owned().into()) in tests/markdown_doc.rs, examples/ui-scenarios/scenarios.rs and the producing-ui-evidence skill sample. If the sidebar namespaces row ids, every caller silently misses the row.

## Todo
- [ ] Expose the mapping once (e.g. a row_id(&SessionId) -> ElementId behind test-support) and use it from tests and scenarios
- [ ] Update the producing-ui-evidence skill sample
