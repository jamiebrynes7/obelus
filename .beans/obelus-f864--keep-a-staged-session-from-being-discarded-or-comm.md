---
# obelus-f864
title: Keep a staged session from being discarded or committed while an attach writes into it
status: todo
type: task
priority: low
created_at: 2026-12-06T13:16:30Z
updated_at: 2026-12-06T13:16:30Z
parent: obelus-mf3m
---

Raised in review of obelus-w7pp.

Queue::attach now writes the attachment bytes outside the store lock (prepare_attachment, PreparedAttachment::write, record_attachment). That is safe today only because the connection layer drives one staged session from one connection, one request at a time, and discards it only after the conversation ends. Nothing in the store states this.

If a future caller breaks it (two tasks attaching to one staged session, or discarding on a timer), discard_staged can overlap a write in flight. create_new may then succeed in a directory remove_dir_all has already walked, leaving a .staging-ob-* directory until the next daemon start.

- [ ] a staged session with an attach in flight cannot be discarded or committed underneath it (e.g. an attaching mark taken in prepare_attachment)
- [ ] a test interleaves prepare_attachment, discard_staged, write and record_attachment and pins the outcome
