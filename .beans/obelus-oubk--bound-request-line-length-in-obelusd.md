---
# obelus-oubk
title: Bound request line length in obelusd
status: todo
type: task
priority: low
created_at: 2026-11-29T12:17:56Z
updated_at: 2026-11-29T12:17:56Z
parent: obelus-255b
---

serve_connection reads lines with no cap, so a newline-free stream grows memory without bound, and a non-UTF-8 line drops the connection without a {"type":"error"} reply. Cap line length (answer Response::Error) and reply to undecodable lines. From code review of obelus-c3u2.
