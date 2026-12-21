---
# obelus-nfk4
title: Mark a session read after 2 seconds open in the focused window
status: completed
type: task
priority: normal
created_at: 2026-12-18T10:43:33Z
updated_at: 2026-12-19T15:10:36Z
parent: obelus-7tjm
blocked_by:
    - obelus-j6rw
---

**Spec:** `docs/specs/2026-12-18-unread-sessions.md` — GUI › Becoming read

## What to build

Opening an unread pending session and keeping it open for 2 seconds while the queue window is key marks it read with no other action. Any way of opening counts: a sidebar click, an `obelus://` URL, or the app opening the next pending session after a decision.

## Acceptance criteria

- [x] An unread pending session open for 2 seconds in the key window is marked read, and its row's dot turns muted
- [x] Opening another session, or the window losing key status, before 2 seconds cancels it; regaining key status with the session still open and unmarked starts the count again from 0
- [x] A session that stops pending before 2 seconds pass is not marked
- [x] The timer marks at most once per opening: a session marked unread from the menu while open stays unread until it is next opened
- [x] A read session starts no timer
- [x] A refused `mark` is logged and otherwise ignored, and is not retried

## Summary of Changes

An unread pending session that stays open for 2 seconds while the queue window is key is now marked read through `QueueWindow::mark`. `ReadCountdown` (in the app's `queue` module) is the per-opening state machine: Stopped, Undetermined, Waiting or Running.
- An opening starts Undetermined and is settled from the queue on open and on every queue change, so a session opened from a cold-launch obelus:// URL before it is listed still counts.
- The window activation observer runs the countdown while the window is key and rewinds it when the window stops being key, so the count starts again from 0.
- A mark from this window ends the countdown, which makes it fire at most once per opening.
- At expiry it marks only if the session is still open, pending and unread.

Covered by integration tests in tests/read_state.rs and a window unit test for the open-before-listed path.
