---
# obelus-uzvb
title: State once that a decided session's diff shows every carried line
status: todo
type: task
created_at: 2026-12-05T12:07:06Z
updated_at: 2026-12-05T12:07:06Z
---

Spawned by obelus-1t5e (ontological and code review).

The rule "a decided session's diff shows every carried line" now lives in two places: ShownLines::of(SessionSummary) picks it when the diff is built (settle_fetch), and QueueWindow::show_every_carried_line_once_decided applies it on each render through ReviewDiff::show_every_carried_line, for a session decided in the app while open. They agree today because both read the session's decision, but a change to one does not reach the other, and ReviewDiff has two ways to say what it shows (a ShownLines at construction, a single-purpose method afterwards).

Make ShownLines the one way: e.g. a ReviewDiff setter taking ShownLines in place of show_every_carried_line, and one place that derives ShownLines for the open session. Note that switching back to AroundChanges would need gpui-kit's default context count, which obelus does not name today.

## Todo
- [ ] One derivation of ShownLines for a session, used at build and on decide
- [ ] ReviewDiff exposes what it shows only through ShownLines
