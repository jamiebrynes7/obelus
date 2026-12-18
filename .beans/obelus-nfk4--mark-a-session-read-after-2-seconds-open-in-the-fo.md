---
# obelus-nfk4
title: Mark a session read after 2 seconds open in the focused window
status: todo
type: task
priority: normal
created_at: 2026-12-18T10:43:33Z
updated_at: 2026-12-18T10:43:38Z
parent: obelus-7tjm
blocked_by:
    - obelus-j6rw
---

**Spec:** `docs/specs/2026-12-18-unread-sessions.md` — GUI › Becoming read

## What to build

Opening an unread pending session and keeping it open for 2 seconds while the queue window is key marks it read with no other action. Any way of opening counts: a sidebar click, an `obelus://` URL, or the app opening the next pending session after a decision.

## Acceptance criteria

- [ ] An unread pending session open for 2 seconds in the key window is marked read, and its row's dot turns muted
- [ ] Opening another session, or the window losing key status, before 2 seconds cancels it; regaining key status with the session still open and unmarked starts the count again from 0
- [ ] A session that stops pending before 2 seconds pass is not marked
- [ ] The timer marks at most once per opening: a session marked unread from the menu while open stays unread until it is next opened
- [ ] A read session starts no timer
- [ ] A refused `mark` is logged and otherwise ignored, and is not retried
