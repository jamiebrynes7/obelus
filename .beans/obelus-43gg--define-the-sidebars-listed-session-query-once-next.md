---
# obelus-43gg
title: Define the sidebar's listed-session query once, next to sidebar.rs
status: todo
type: task
created_at: 2026-12-04T21:48:20Z
updated_at: 2026-12-04T21:48:20Z
---

Spawned by obelus-u9f8, which added tests/listed_sessions::listed_titles (ListItem rows whose path contains the "sidebar" element id). Remaining splits found in its review:

- queue_window.rs's grouped `sidebar()` helper still reads every Role::List and Role::ListItem in the window unscoped; it would report a phantom group once anything outside the sidebar renders a Role::List.
- The "sidebar" id is a string literal copied out of src/ui/sidebar.rs into tests/; renaming it makes every listed wait time out rather than fail clearly. Related: obelus-7bxe (sidebar row element id in one place).
- The examples/ui-scenarios harness waits on `find_all_by_role(Role::ListItem).len() == N` (scenarios/content.rs, recorded_decision.rs, sidebar.rs, file_tree.rs, session_header.rs, review_description.rs), which also counts markdown list items.

- [ ] Expose the sidebar's scoped rows from obelus-app behind a test-support feature, next to sidebar.rs
- [ ] Build listed_titles, queue_window's grouping and the ui-scenarios waits on it
