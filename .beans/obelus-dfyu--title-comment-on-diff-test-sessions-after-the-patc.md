---
# obelus-dfyu
title: Title comment_on_diff test sessions after the patch they review
status: todo
type: task
priority: low
created_at: 2026-12-08T22:02:32Z
updated_at: 2026-12-08T22:02:32Z
parent: obelus-255b
---

Spawned by obelus-fj3v's ontological review. open_review in crates/obelus-app/tests/comment_on_diff.rs files every session as "Socket errors" whatever patch it gets, so long-file.patch and two-hunks.patch reviews carry a title that names socket.patch's content. Take the title from the caller, or derive it from the fixture, so a test's session reads as what it reviews.
