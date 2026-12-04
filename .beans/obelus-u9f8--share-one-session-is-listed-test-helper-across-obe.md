---
# obelus-u9f8
title: Share one 'session is listed' test helper across obelus-app tests
status: completed
type: task
priority: normal
created_at: 2026-12-02T14:41:57Z
updated_at: 2026-12-04T21:48:26Z
---

Spawned by obelus-hd7n. The obelus-app integration tests each decide 'the session is listed' their own way: `listed_titles` (ListItem rows) in decide_session.rs and done_view.rs, `is_listed` in comment_on_diff.rs, a `sidebar` helper in queue_window.rs, and unscoped `try_find_by_label(title)` in review_diff.rs:67 and markdown_doc.rs:103,135,160. The unscoped ones become ambiguous (and panic) once a session is open, because session-header > session-title carries the same label; they are safe today only because they run before a session opens.

- [x] One shared test-support helper decides whether a session title is listed in the sidebar, and every obelus-app test uses it

## Summary of Changes

Added tests/listed_sessions/mod.rs with `listed_titles(window)`: the labels of Role::ListItem rows under the `sidebar` element. It replaces the local `listed_titles` copies (decide_session, done_view) and `is_listed` (comment_on_diff), and the unscoped `try_find_by_label(title)` waits in review_diff, markdown_doc, file_tree, review_description and queue_window. queue_window's open_session also clicks the row within the sidebar. Scoping excludes both the session header's title and markdown list items. Follow-up: obelus-43gg.
