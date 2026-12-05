---
# obelus-43gg
title: Define the sidebar's listed-session query once, next to sidebar.rs
status: completed
type: task
priority: normal
created_at: 2026-12-04T21:48:20Z
updated_at: 2026-12-05T12:14:04Z
---

Spawned by obelus-u9f8, which added tests/listed_sessions::listed_titles (ListItem rows whose path contains the "sidebar" element id). Remaining splits found in its review:

- queue_window.rs's grouped `sidebar()` helper still reads every Role::List and Role::ListItem in the window unscoped; it would report a phantom group once anything outside the sidebar renders a Role::List.
- The "sidebar" id is a string literal copied out of src/ui/sidebar.rs into tests/; renaming it makes every listed wait time out rather than fail clearly. Related: obelus-7bxe (sidebar row element id in one place).
- The examples/ui-scenarios harness waits on `find_all_by_role(Role::ListItem).len() == N` (scenarios/content.rs, recorded_decision.rs, sidebar.rs, file_tree.rs, session_header.rs, review_description.rs), which also counts markdown list items.

- [x] Expose the sidebar's scoped rows from obelus-app behind a test-support feature, next to sidebar.rs
- [x] Build listed_titles, queue_window's grouping and the ui-scenarios waits on it

## Summary of Changes

Moved the listed-session query into obelus-app as src/ui/listed_sessions.rs, behind test-support and re-exported from obelus_app::test_support: listed_titles (row labels under the sidebar), listed_pending_groups (pending session groups, by GROUP_ID_PREFIX, with their rows) and listed_row (a row by its title, panicking on duplicates). sidebar.rs now names SIDEBAR_ID and GROUP_ID_PREFIX and the query reads them, so a rename cannot silently break the waits. tests/listed_sessions is gone; queue_window uses listed_pending_groups and listed_row; the ui-scenarios waits, the obelus CLI app test and the producing-ui-evidence skill sample use the helpers instead of counting Role::ListItem or looking up an unscoped label. New test markdown_doc::a_doc_s_list_items_are_not_listed_as_sessions pins that a doc's list items are not listed. Follow-up: obelus-frbm.
