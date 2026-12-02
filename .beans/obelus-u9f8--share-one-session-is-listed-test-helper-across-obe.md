---
# obelus-u9f8
title: Share one 'session is listed' test helper across obelus-app tests
status: todo
type: task
created_at: 2026-12-02T14:41:57Z
updated_at: 2026-12-02T14:41:57Z
---

Spawned by obelus-hd7n. The obelus-app integration tests each decide 'the session is listed' their own way: `listed_titles` (ListItem rows) in decide_session.rs and done_view.rs, `is_listed` in comment_on_diff.rs, a `sidebar` helper in queue_window.rs, and unscoped `try_find_by_label(title)` in review_diff.rs:67 and markdown_doc.rs:103,135,160. The unscoped ones become ambiguous (and panic) once a session is open, because session-header > session-title carries the same label; they are safe today only because they run before a session opens.

- [ ] One shared test-support helper decides whether a session title is listed in the sidebar, and every obelus-app test uses it
